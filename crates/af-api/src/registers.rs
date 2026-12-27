//! What is listed of the case: its problems, its evidence, and the claims the
//! evidence supports; and the changes of the evidence.

use std::collections::HashMap;

use crate::contract::{self, ArgumentValue, DiagnosticCounts, EditResult, MessageArgument};
use crate::drawing::shown_view;
#[cfg(test)]
use crate::reference;
use crate::refusals::{NOTHING_OPEN, OUT_OF_DATE, not_made, refused};
use crate::reviewing::DescribedNames;
use crate::texts::evidence_away;
use crate::{Core, convert, gsn_metamodel, kept};
use af_gsn::commands::{self};
use af_gsn::view::{self, View};
use af_gsn::wellformed::{Finding, Rule};

/// The problem list of `listed`, the problems of a document whose view is
/// `view` (`af_problems::problems`), with the open findings of `review`, at
/// `revision`: every problem counted by its severity, those of the diagram
/// among the information, each with its repairs.
pub(crate) fn problem_list(
    listed: Vec<af_problems::Problem>,
    document: &sacm::model::Document,
    view: &View,
    revision: u32,
    review: &af_review::Review,
) -> contract::Problems {
    let mut counts = DiagnosticCounts::default();
    // What the repairs read of the case, made once for the whole list (H4).
    let repairs = commands::Repairs::new(document, view);
    let pattern_repairs = commands::PatternRepairs::new(document, view);
    // What a review may be of, by its id, and whether it is drawn as a node.
    let mut reviewed = HashMap::new();
    for (node, drawn) in (view.nodes.iter().map(|node| (node, true)))
        .chain(view.descriptions.iter().map(|node| (node, false)))
    {
        reviewed.entry(node.id.as_str()).or_insert((node, drawn));
    }
    // A relationship a repair leaves with its description, named once (#944).
    let mut names = DescribedNames::default();
    let drawn = |id: &str| {
        let (node, drawn) = *reviewed.get(id)?;
        drawn.then_some(node)
    };
    let found = |finding: &Finding| {
        // As before: each finding's read the case again.
        #[cfg(test)]
        if reference::searching() {
            return commands::repairs(document, view, finding);
        }
        repairs.of(finding)
    };
    let problems = af_problems::with_review(listed, document, view, review)
        .into_iter()
        .map(|problem| {
            let severity = match problem.severity {
                af_problems::Severity::Error => {
                    counts.errors += 1;
                    contract::ProblemSeverity::Error
                }
                af_problems::Severity::Warning => {
                    counts.warnings += 1;
                    contract::ProblemSeverity::Warning
                }
                af_problems::Severity::Info => {
                    counts.infos += 1;
                    contract::ProblemSeverity::Info
                }
            };
            // TP14: a problem inside a pattern package is the pattern's,
            // which no edit changes, so it offers no repair: none of the
            // GSN rules', the pattern checks' or the registers'.
            let read_only = problem
                .elements
                .iter()
                .any(|id| af_terms::scope::pattern_package_id(document, id).is_some());
            // F1: a GSN problem is its finding, whose repairs the rules say.
            let finding = (problem.source == af_problems::Source::Gsn && !read_only)
                .then(|| {
                    Rule::ALL
                        .into_iter()
                        .find(|rule| rule.code() == problem.code)
                })
                .flatten()
                .map(|rule| Finding {
                    rule,
                    nodes: problem.elements.clone(),
                    relationship: problem.relationship.clone(),
                });
            // T3 (TP8): a pattern check, whose repairs its rule says.
            let checked = (problem.source == af_problems::Source::Gsn && !read_only)
                .then(|| {
                    af_gsn::parameters::PatternRule::ALL
                        .into_iter()
                        .find(|rule| rule.code() == problem.code)
                })
                .flatten()
                .map(|rule| af_gsn::parameters::PatternFinding {
                    rule,
                    elements: problem.elements.clone(),
                    argument: problem.arguments.first().and_then(|(name, value)| {
                        let name = ["token", "tokens", "topic"]
                            .into_iter()
                            .find(|known| known == name)?;
                        match value {
                            af_problems::Value::Text(text) => Some((name, text.clone())),
                            af_problems::Value::Count(_) => None,
                        }
                    }),
                });
            // W52, W103: a Resource or an Artifact nothing cites is removed.
            let uncited = (problem.source == af_problems::Source::Evidence && !read_only)
                .then(|| {
                    use af_registers::problems::Rule;
                    let artifact = if problem.code == Rule::ResourceUncited.code() {
                        false
                    } else if problem.code == Rule::ArtifactUncited.code() {
                        true
                    } else {
                        return None;
                    };
                    Some((problem.elements.first().cloned()?, artifact))
                })
                .flatten();
            let mut problem = convert::problem(problem, severity, &reviewed, view);
            if let Some(finding) = finding {
                problem.repairs = found(&finding)
                    .into_iter()
                    .map(|repair| convert::repair(repair, document, view, drawn, &mut names))
                    .collect();
            }
            if let Some(checked) = checked {
                problem.repairs = pattern_repairs
                    .of(&checked)
                    .into_iter()
                    .map(|repair| convert::repair(repair, document, view, drawn, &mut names))
                    .collect();
            }
            // #1307: the case's texts with no language, offered the dialog
            // that tags them (#1195).
            if problem.code == af_problems::UNTAGGED {
                problem.repairs = vec![contract::ProblemRepair::TagUntagged {}];
            }
            if let Some((element, artifact)) = uncited {
                problem.repairs = vec![if artifact {
                    // Raised only in a file that names nothing by an
                    // href: `af_registers::problems` asked it of this same
                    // document, so the hrefs are not read again here
                    // (#1407).
                    let refusal =
                        af_registers::edit::artifact_removal_with(document, &element, || false)
                            .map(|refusal| refusal.code().to_owned());
                    contract::ProblemRepair::RemoveArtifact {
                        artifact: element,
                        refusal,
                    }
                } else {
                    let refusal =
                        af_registers::edit::resource_removal_with(document, &element, || false)
                            .map(|refusal| refusal.code().to_owned());
                    contract::ProblemRepair::RemoveResource {
                        resource: element,
                        refusal,
                    }
                }];
            }
            problem
        })
        .collect();
    contract::Problems {
        revision,
        review_revision: review.revision(),
        problems,
        counts,
    }
}

/// The SCCG catalogue as the contract gives it (`Core::guidelines`).
pub(crate) fn guidelines() -> Option<contract::Guidelines> {
    let catalogue = af_sccg::built_in().ok()?;
    let roles = [
        af_sccg::Role::Claim,
        af_sccg::Role::Strategy,
        af_sccg::Role::Evidence,
        af_sccg::Role::Context,
        af_sccg::Role::Assumption,
        af_sccg::Role::Justification,
        af_sccg::Role::Challenge,
    ];
    // Each profile's roles: those whose GSN element it applies to.
    let roles_of = |profile: &str| -> Vec<String> {
        roles
            .iter()
            .filter(|role| {
                af_sccg::profile_of(catalogue, **role).is_some_and(|found| found.id == profile)
            })
            .map(|role| role.as_str().to_owned())
            .collect()
    };
    let source_name = |id: &str| {
        catalogue
            .reference_sources
            .iter()
            .find(|source| source.id == id)
            .map_or_else(|| id.to_owned(), |source| source.display_name.clone())
    };
    Some(contract::Guidelines {
        sccg_version: catalogue.sccg_version.clone(),
        schema_version: catalogue.schema_version.clone(),
        title: catalogue.document.title.clone(),
        copyright: catalogue.document.copyright.clone(),
        licence: contract::GuidelineLicence {
            id: catalogue.document.license.id.clone(),
            name: catalogue.document.license.name.clone(),
            url: catalogue.document.license.url.clone(),
        },
        categories: catalogue
            .categories
            .iter()
            .map(|category| contract::GuidelineCategory {
                id: category.id.clone(),
                title: category.title.clone(),
            })
            .collect(),
        guidelines: catalogue
            .guidelines
            .iter()
            .map(|guideline| contract::Guideline {
                id: guideline.id.clone(),
                category: guideline.category.clone(),
                title: guideline.title.clone(),
                statement: guideline.statement.clone(),
                short_rule: guideline.short_rule.clone(),
                rationale: guideline.rationale.clone(),
                review_prompts: guideline.review_prompts.clone(),
                examples: contract::GuidelineExamples {
                    bad: guideline.examples.bad.clone(),
                    good: guideline.examples.good.clone(),
                    problem: guideline.examples.problem.clone(),
                },
                references: guideline
                    .references
                    .iter()
                    .map(|reference| contract::GuidelineReference {
                        source: reference.source_id.clone(),
                        name: source_name(&reference.source_id),
                        clauses: reference.clauses.clone(),
                    })
                    .collect(),
                repairs: guideline
                    .tool
                    .repair
                    .iter()
                    .map(|repair| contract::GuidelineRepair {
                        action: repair.action.clone(),
                        statement: repair.statement.clone(),
                        element_role: repair.element_role.clone(),
                        attach_to: repair.attach_to.clone(),
                    })
                    .collect(),
                distinguish_from: guideline
                    .distinguish_from
                    .iter()
                    .map(|other| contract::GuidelineDistinction {
                        id: other.id.clone(),
                        note: other.note.clone(),
                    })
                    .collect(),
                roles: catalogue
                    .review_profiles
                    .iter()
                    .filter(|profile| profile.guideline_ids.contains(&guideline.id))
                    .flat_map(|profile| roles_of(&profile.id))
                    .collect(),
            })
            .collect(),
        retired: catalogue
            .retired_guidelines
            .iter()
            .map(|retired| contract::RetiredGuideline {
                id: retired.id.clone(),
                title: retired.title.clone(),
                replaced_by: retired.replaced_by.clone(),
                retired_in: retired.retired_in.clone(),
                note: retired.note.clone(),
            })
            .collect(),
        prechecks: catalogue
            .prechecks
            .iter()
            .map(|precheck| contract::GuidelinePrecheck {
                id: precheck.id.clone(),
                display_name: precheck.display_name.clone(),
                guideline_ids: precheck.related_guideline_ids.clone(),
                interpretation: precheck.interpretation.clone(),
            })
            .collect(),
        packages: catalogue
            .data_packages
            .iter()
            .map(|package| contract::GuidelinePackage {
                id: package.id.clone(),
                display_name: package.display_name.clone(),
            })
            .collect(),
        profiles: catalogue
            .review_profiles
            .iter()
            .map(|profile| contract::GuidelineProfile {
                id: profile.id.clone(),
                display_name: profile.display_name.clone(),
                description: profile.description.clone(),
                roles: roles_of(&profile.id),
                guideline_ids: profile.guideline_ids.clone(),
                passes: profile
                    .review_passes
                    .iter()
                    .map(|pass| contract::GuidelinePass {
                        id: pass.id.clone(),
                        display_name: pass.display_name.clone(),
                        question: pass.question.clone(),
                        guideline_ids: pass.guideline_ids.clone(),
                    })
                    .collect(),
            })
            .collect(),
    })
}

/// An argument of a refusal: a name, an id or a count. libSACM's English
/// prose is left out (`None`), since the core sends codes, not sentences.
pub(crate) fn argument(argument: &sacm::diagnostic::Argument) -> Option<MessageArgument> {
    let value = match argument.value() {
        sacm::diagnostic::ArgumentValue::Count(count) => ArgumentValue::Count(*count),
        sacm::diagnostic::ArgumentValue::Prose(_) => return None,
        other => ArgumentValue::Text(other.to_string()),
    };
    Some(MessageArgument {
        name: argument.name().to_owned(),
        value,
        language: None,
    })
}

/// What a piece of evidence supports or challenges, in the contract's form.
pub(crate) fn evidence_target(target: af_registers::evidence::Target) -> contract::EvidenceTarget {
    use af_registers::evidence::Target;
    match target {
        Target::Node(node) => contract::EvidenceTarget::Node {
            id: node.id,
            identifier: node.identifier,
        },
        Target::Line {
            relationship,
            from,
            to,
        } => contract::EvidenceTarget::Line {
            relationship,
            from: contract::EvidenceNode {
                id: from.id,
                identifier: from.identifier,
            },
            to: Box::new(evidence_target(*to)),
        },
        Target::Relationship { relationship } => {
            contract::EvidenceTarget::Relationship { relationship }
        }
    }
}

impl Core {
    /// The problem list of the open document at its revision, derived once
    /// per revision. `None` when nothing is open.
    pub fn problems(&mut self) -> Option<contract::Problems> {
        let revision = self.revision;
        let open = self.open.as_mut()?;
        let problems = open.problems.get_or_insert_with(|| {
            let document = open.session.document();
            // The document's problems, kept while only the review changes:
            // a finding filed makes the review's part alone again.
            let listed = kept(&open.kept.listed, || {
                Some(gsn_metamodel::listed(
                    &open.read,
                    document,
                    &open.view,
                    open.read_only,
                ))
            })
            .unwrap_or_default();
            let mut list = problem_list(listed, document, &open.view, revision, &open.review);
            // A file open read-only (GF-1) is never changed: no repair is
            // offered, as none is made (AF-EDIT-126).
            if open.read_only {
                for problem in &mut list.problems {
                    problem.repairs.clear();
                }
            }
            list
        });
        Some(problems.clone())
    }

    /// The evidence register (EV1 to EV6, EV8): each node drawn as a
    /// Solution, with its locations in the interface language; `None` when
    /// nothing is open.
    pub fn evidence(&self) -> Option<contract::EvidenceRegister> {
        let open = self.open.as_ref()?;
        kept(&open.kept.evidence, || self.evidence_made())
    }

    /// The web addresses the open case holds, as written (#1038, CS9): each
    /// candidate (`af_weblink::candidates`) in its evidence locations and in
    /// the names and statements of the nodes it draws, in the interface
    /// language, of the package shown, and of every pattern's copy in it,
    /// shown or not: every text Element Properties lists an address of
    /// (`element_details` reads a node from these views). What the desktop shell opens, and
    /// nothing else: the shell reads each with the parser before comparing.
    /// Empty when nothing is open.
    pub fn addresses(&self) -> Vec<String> {
        let Some(open) = self.open.as_ref() else {
            return Vec::new();
        };
        let document = open.session.document();
        let shown = open
            .package
            .as_deref()
            .and_then(|package| shown_view(document, &open.view, package, &open.reads));
        // Every pattern's copy in the case, shown or not: Element Properties
        // reads a node of one from its own view (`element_details`).
        let copies: Vec<view::View> = af_terms::scope::pattern_packages(document)
            .iter()
            .filter_map(|package| view::pattern_view(document, package.id().as_str(), &open.reads))
            .collect();
        let mut texts: Vec<String> = Vec::new();
        for view in std::iter::once(&open.view)
            .chain(shown.as_ref())
            .chain(&copies)
        {
            for node in view.nodes.iter().chain(&view.descriptions) {
                texts.extend(node.name.iter().chain(&node.statement).cloned());
            }
        }
        if let Some(register) = self.evidence() {
            for row in register.rows {
                texts.extend(row.locations.into_iter().map(|location| location.text));
            }
        }
        let mut found = std::collections::BTreeSet::new();
        for text in &texts {
            for range in af_weblink::candidates(text) {
                found.insert(text[range].to_owned());
            }
        }
        found.into_iter().collect()
    }

    /// The evidence register, made from the document shown (`evidence`).
    fn evidence_made(&self) -> Option<contract::EvidenceRegister> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let rows =
            af_registers::evidence::evidence(open.session.document(), &open.view, &open.reads)
                .into_iter()
                .map(|row| contract::EvidenceRow {
                    id: row.id,
                    identifier: row.identifier,
                    name: row.name,
                    statement: row.statement,
                    name_language: row.name_language,
                    statement_language: row.statement_language,
                    counter: row.counter,
                    package: row.package,
                    supports: row.supports.into_iter().map(evidence_target).collect(),
                    challenges: row.challenges.into_iter().map(evidence_target).collect(),
                    away_supports: row.away_supports.into_iter().map(evidence_away).collect(),
                    away_challenges: row.away_challenges.into_iter().map(evidence_away).collect(),
                    cites: row
                        .cites
                        .into_iter()
                        .map(|cited| contract::EvidenceCited {
                            id: cited.id,
                            class: cited.class.map(str::to_owned),
                            name: cited.name,
                            name_language: cited.name_language,
                        })
                        .collect(),
                    hrefs: row.hrefs,
                    locations: row
                        .locations
                        .into_iter()
                        .map(|location| contract::EvidenceLocation {
                            texts: convert::lang_text(
                                document,
                                &document
                                    .get(&location.resource)
                                    .and_then(|resource| resource.location())
                                    .map(|values| values.values().to_vec())
                                    .unwrap_or_default(),
                                &open.reads,
                            ),
                            resource: location.resource,
                            text: location.text,
                            shared_with: location.shared_with,
                        })
                        .collect(),
                    artifacts: row
                        .artifacts
                        .into_iter()
                        .map(|artifact| contract::EvidenceArtifact {
                            artifact: artifact.artifact,
                            name: artifact.name,
                            name_language: artifact.name_language,
                            version: artifact.version,
                            date: artifact.date,
                            owner: artifact.owner,
                            status: artifact.status,
                            covers: artifact
                                .covers
                                .into_iter()
                                .map(|covered| contract::CoveredInput {
                                    input: covered.input,
                                    key: covered.key,
                                    name: covered.name,
                                    name_language: covered.name_language,
                                    version: covered.version,
                                })
                                .collect(),
                        })
                        .collect(),
                })
                .collect();
        Some(contract::EvidenceRegister {
            revision: self.revision,
            language: open.reads.clone(),
            rows,
        })
    }

    /// The location written in the interface language, unchecked, as
    /// [`Core::set_text`].
    pub fn set_evidence_location(
        &mut self,
        evidence: &str,
        resource: Option<&str>,
        new_package_name: &str,
        text: &str,
    ) -> EditResult {
        let language = self.language.clone();
        self.set_evidence_location_as(evidence, resource, new_package_name, text, &language, false)
    }

    /// [`Core::set_evidence_location_as`], `language` checked to be one of
    /// the case's two.
    pub fn set_evidence_location_in(
        &mut self,
        evidence: &str,
        resource: Option<&str>,
        new_package_name: &str,
        text: &str,
        language: &str,
    ) -> EditResult {
        self.set_evidence_location_as(evidence, resource, new_package_name, text, language, true)
    }

    /// Sets the location of the evidence `evidence`, in `language`, one of
    /// the two ([`Core::edit_languages`]; else `AF-EDIT-127`), to `text`
    /// (W45, W46; LG1): in the `Resource` `resource` it cites, or, with
    /// none, in a new one, placed in an artifact package named
    /// `new_package_name` when the file has none. An empty text clears the
    /// value in `language`. `Unchanged` when it was that already.
    ///
    /// With `checked` false, `language` is written without that check: the
    /// interface language the page writes in until it chooses (LG2).
    fn set_evidence_location_as(
        &mut self,
        evidence: &str,
        resource: Option<&str>,
        new_package_name: &str,
        text: &str,
        language: &str,
        checked: bool,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = if checked {
            match self.written_in(language) {
                Ok(language) => language,
                Err(refusal) => return refusal,
            }
        } else {
            language.to_owned()
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let place = af_registers::edit::Place {
            resource,
            new_package_name,
            new_package_language: Some(&self.language),
        };
        match open
            .session
            .set_evidence_location(&open.view, evidence, place, text, &language)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// Sets `field`, the name, the version, the date, the owner or the
    /// status (W112), of the `Artifact`
    /// `artifact` the evidence `evidence` cites, or with none named of the
    /// only one it cites, or of a new one, which holds that alone, placed in
    /// an artifact package named `new_package_name` when the file has none
    /// (W53). An empty text clears it, and never removes the `Artifact`.
    /// `Unchanged` when it was that already.
    ///
    /// A name is written in `language`, checked as a node's name is
    /// (LG6; else `AF-EDIT-127`): one of the case's two, or the one the
    /// name has. With none, the name keeps its own, and a new one is
    /// English, as the page writes until it offers the two (LG2). The other
    /// fields are in no language, and `language` is not used.
    pub fn set_evidence_artifact(
        &mut self,
        evidence: &str,
        artifact: Option<&str>,
        new_package_name: &str,
        field: contract::ArtifactField,
        text: &str,
        language: Option<&str>,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let field = match field {
            contract::ArtifactField::Name => af_registers::edit::ArtifactField::Name,
            contract::ArtifactField::Version => af_registers::edit::ArtifactField::Version,
            contract::ArtifactField::Date => af_registers::edit::ArtifactField::Date,
            contract::ArtifactField::Owner => af_registers::edit::ArtifactField::Owner,
            contract::ArtifactField::Status => af_registers::edit::ArtifactField::Status,
        };
        let language = match (field, language) {
            (af_registers::edit::ArtifactField::Name, Some(asked)) => {
                let held = self.open.as_ref().and_then(|open| {
                    af_registers::edit::artifact_set(open.session.document(), evidence, artifact)
                        .and_then(|element| element.name()?.lang().map(str::to_owned))
                });
                match self.name_written_in(held, asked) {
                    Ok(language) => Some(language),
                    Err(refusal) => return refusal,
                }
            }
            _ => None,
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let place = af_registers::edit::ArtifactPlace {
            artifact,
            new_package_name,
            new_package_language: Some(&self.language),
        };
        match open.session.set_evidence_artifact(
            &open.view,
            evidence,
            place,
            field,
            text,
            language.as_deref(),
        ) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// What a piece of evidence may cite (W101, #1380): every `Artifact`
    /// and `Resource` of the open file, with the evidence citing each;
    /// locations in the interface language. `None` when nothing is open.
    pub fn citable_evidence(&self) -> Option<contract::CitableEvidence> {
        let open = self.open.as_ref()?;
        let rows =
            af_registers::evidence::citable(open.session.document(), &open.view, &open.reads)
                .into_iter()
                .map(|row| contract::CitableRow {
                    id: row.id,
                    class: row.class.to_owned(),
                    name: row.name,
                    name_language: row.name_language,
                    location: row.location,
                    version: row.version,
                    date: row.date,
                    owner: row.owner,
                    status: row.status,
                    cited_by: row
                        .cited_by
                        .into_iter()
                        .map(|node| contract::EvidenceNode {
                            id: node.id,
                            identifier: node.identifier,
                        })
                        .collect(),
                })
                .collect();
        Some(contract::CitableEvidence {
            revision: self.revision,
            language: open.reads.clone(),
            rows,
        })
    }

    /// The evidence `evidence` cites the `Artifact` or `Resource` `element`
    /// the file holds already, after what it cites already (W101, #1380):
    /// nothing about the element changes. Refused for what is no Solution
    /// or an away one (AF-EVID-001), no `Artifact` or `Resource` of the file
    /// (AF-EVID-011), and one it cites already (AF-EVID-012).
    pub fn cite_evidence(&mut self, evidence: &str, element: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.cite_evidence(&open.view, evidence, element) {
            Ok(record) => self.changed(&record, None),
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// The inputs the open file has (V37, #1489): what a report may be said
    /// to cover without naming it anew. `None` when nothing is open.
    pub fn case_inputs(&self) -> Option<contract::CaseInputs> {
        let open = self.open.as_ref()?;
        Some(contract::CaseInputs {
            revision: self.revision,
            inputs: af_registers::covers::inputs(open.session.document())
                .into_iter()
                .map(|input| contract::CaseInput {
                    key: input.key,
                    name: input.name,
                    name_language: input.name_language,
                    versions: input.versions,
                })
                .collect(),
        })
    }

    /// The report `artifact` covers the input with the key `key` at
    /// `version`, in place of any other version of it, or with no version
    /// stops covering it (W106, #1489), for this report alone. `name`, in
    /// `language`, is for a key the file has no input for. `Unchanged` when
    /// it was so already.
    ///
    /// A name's language is checked as a new node's is (LG6; else
    /// `AF-EDIT-127`): one of the case's two.
    pub fn set_covers(
        &mut self,
        artifact: &str,
        key: &str,
        name: Option<&str>,
        language: Option<&str>,
        version: Option<&str>,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match language.filter(|language| !language.is_empty()) {
            Some(asked) => match self.name_written_in(None, asked) {
                Ok(language) => Some(language),
                Err(refusal) => return refusal,
            },
            None => None,
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.set_covers(af_registers::covers::Covering {
            artifact,
            key,
            name,
            language: language.as_deref(),
            version,
        }) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// The evidence `evidence` stops citing the `Artifact` or `Resource`
    /// `element` (W104, #1380): only the citation goes, never the element,
    /// and every other piece of evidence citing it still does. Refused for
    /// what is no Solution or an away one (AF-EVID-001), an element it does
    /// not cite directly (AF-EVID-017), one that is no `Artifact` or
    /// `Resource` (AF-EVID-018), and inside a pattern's copy (AF-EDIT-103).
    pub fn stop_citing(&mut self, evidence: &str, element: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.stop_citing(&open.view, evidence, element) {
            Ok(record) => self.changed(&record, None),
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the `Resource` `resource`, which nothing cites, with what it
    /// holds (W52), as asked at `revision`: asked at another, it is refused
    /// (AF-EDIT-009). The repair of its AF-REG-003 problem.
    pub fn remove_resource(&mut self, resource: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.remove_resource(resource) {
            Ok(record) => self.changed(&record, None),
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the `Artifact` `artifact`, which nothing cites, with what it
    /// holds (W103, #1380), as asked at `revision`: asked at another, it is
    /// refused (AF-EDIT-009). The repair of its AF-REG-005 problem.
    pub fn remove_artifact(&mut self, artifact: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.remove_artifact(artifact) {
            Ok(record) => self.changed(&record, None),
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// The CSE register (CA-2, CA-3): each claim with its evidence and its
    /// argument, in the view's order; texts in the interface language.
    /// `None` when nothing is open.
    pub fn cse(&self) -> Option<contract::CseRegister> {
        let open = self.open.as_ref()?;
        kept(&open.kept.cse, || self.cse_made())
    }

    /// The CSE register, made from the document shown (`cse`).
    fn cse_made(&self) -> Option<contract::CseRegister> {
        let open = self.open.as_ref()?;
        let side = |side: af_registers::cse::Side| contract::CseSide {
            id: side.id,
            identifier: side.identifier,
            name: side.name,
            statement: side.statement,
            name_language: side.name_language,
            statement_language: side.statement_language,
        };
        let node = |node: af_registers::evidence::NodeRef| contract::EvidenceNode {
            id: node.id,
            identifier: node.identifier,
        };
        let rows = af_registers::cse::claims(open.session.document(), &open.view, &open.reads)
            .into_iter()
            .map(|claim| contract::CseClaim {
                node: side(claim.node),
                of_relationship: claim.of_relationship,
                defeated: claim.defeated,
                module: claim.module,
                module_name: claim.module_name,
                evidence: claim
                    .evidence
                    .into_iter()
                    .map(|piece| contract::CsePiece {
                        line: contract::CseLine {
                            relationship: piece.line.relationship,
                            from: piece.line.from,
                            to: piece.line.to,
                        },
                        evidence: side(piece.evidence),
                        counter: piece.counter,
                        against: piece.against.map(|against| contract::CseAgainst {
                            relationship: against.relationship,
                            by: against.by.into_iter().map(node).collect(),
                            defeated: against.defeated,
                            context: against.context,
                            challenge: against.challenge,
                        }),
                        via: piece.via.map(node),
                        through: piece.through.into_iter().map(node).collect(),
                        away: piece.away.map(|away| contract::CseAway {
                            id: away.id,
                            module: away.module_name,
                        }),
                        package: piece.package,
                        defeated: piece.defeated,
                        locations: piece.locations,
                    })
                    .collect(),
                justifications: claim
                    .justifications
                    .into_iter()
                    .map(|justification| contract::CseJustification {
                        node: side(justification.node),
                        on: node(justification.on),
                    })
                    .collect(),
                acps: claim
                    .acps
                    .into_iter()
                    .map(|acp| contract::CseAcp {
                        claim: acp.claim,
                        label: acp.label,
                        package: acp.package,
                        relationship: acp.relationship,
                        on: acp.on.into_iter().map(node).collect(),
                        name: acp.name,
                        statement: acp.statement,
                        name_language: acp.name_language,
                        statement_language: acp.statement_language,
                    })
                    .collect(),
            })
            .collect();
        // A case of modules shows each claim's (CA-4): more than one of the
        // modules its architecture view draws (CA9), a confidence module (A11)
        // not counted, as it argues about another module's argument.
        let document = open.session.document();
        let confidence = view::confidence_modules(document, &open.view);
        let modules = af_gsn::architecture::case_modules(document)
            .into_iter()
            .filter(|module| !confidence.contains(module))
            .count();
        Some(contract::CseRegister {
            revision: self.revision,
            language: open.reads.clone(),
            modular: modules > 1,
            rows,
        })
    }

    /// The SCCG catalogue built in (milestone 3, step 5; SG1 to SG4): the
    /// same for every case, with none open too, made once. `None` only when
    /// the catalogue built in is refused, which its tests do not let pass.
    pub fn guidelines(&self) -> Option<contract::Guidelines> {
        static MADE: std::sync::OnceLock<Option<contract::Guidelines>> = std::sync::OnceLock::new();
        MADE.get_or_init(guidelines).clone()
    }
}
