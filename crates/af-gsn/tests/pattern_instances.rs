//! The case's checks of a pattern's use (pattern templates plan, T5; R36,
//! W82 and AF-GSN-033 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! An instance names its pattern element by `abstractForm` (W81): what it
//! instantiates is read from that (R36); a token its pattern declares, left
//! in its texts, is a parameter left unfilled (AF-GSN-033); and the copy of
//! the pattern is removed whole only while no instance names it (W82).

use af_gsn::commands::{
    AddError, BallAnswer, PatternUse, Refusal, TextField, new_case, pattern_removal,
    remove_pattern, set_text, use_pattern,
};
use af_gsn::parameters::{PatternRule, check};
use af_gsn::pattern::instance_of;
use af_gsn::view::{View, view};
use af_terms::scope::{pattern_package_id, pattern_packages};
use sacm::edit::{
    self, CreateArgumentReasoning, CreateClaim, CreateDescription, SetAssertionDeclaration,
    SetFlag, SetReferences,
};
use sacm::model::{
    AssertionDeclaration, Document, ElementKind as SacmKind, Flag, LangString, ReferenceEnd,
};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn strict(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "the strict read reported {:?}",
                output.diagnostics()
            );
            output.document().clone()
        }
        Err(error) => panic!("a strict read refused the file: {error:?}"),
    }
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    strict(&bytes)
}

/// Written and read back strictly, with no diagnostic from the read or
/// from libSACM's validation.
fn round_trip(document: &Document) -> Document {
    let written = xmi::write(document, &WriteOptions::default()).expect("written");
    let read = strict(written.as_bytes());
    assert!(
        sacm::validation::validate(&read).is_empty(),
        "{:?}",
        sacm::validation::validate(&read)
    );
    read
}

/// A new case with `pattern-use.sacm.xmi` used on its G1: `commands` the
/// instances of G2's solid ball, A1 included or not, `{list}` given as
/// `list`. The case, and the SACM id of the copy.
fn used(commands: &[&str], assumption: bool, list: &str) -> (Document, String) {
    used_of(&sample("pattern-use.sacm.xmi"), commands, assumption, list)
}

/// As [`used`], with `pattern` in place of `pattern-use.sacm.xmi`.
fn used_of(
    pattern: &Document,
    commands: &[&str],
    assumption: bool,
    list: &str,
) -> (Document, String) {
    let made = new_case("Shell case", "Main argument").expect("made");
    let mut document = made.document;
    let values = vec![("{list}".to_owned(), list.to_owned())];
    let balls = [
        BallAnswer::Optional {
            element: "A1".to_owned(),
            within: Vec::new(),
            included: assumption,
        },
        BallAnswer::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: commands
                .iter()
                .map(|name| vec![("{command}".to_owned(), (*name).to_owned())])
                .collect(),
        },
    ];
    let request = PatternUse {
        pattern,
        goal: Some(&made.goal),
        package: None,
        values: &values,
        balls: &balls,
        choices: &[],
        take_statement: true,
        language: "en",
    };
    let shown = view(&document, "en");
    let used = use_pattern(&mut document, &shown, &request, "en").expect("built");
    (document, used.copy)
}

fn node_saying<'v>(view: &'v View, statement: &str) -> &'v af_gsn::view::Node {
    view.nodes
        .iter()
        .find(|node| node.statement.as_deref() == Some(statement))
        .unwrap_or_else(|| panic!("no node says {statement:?}"))
}

fn left(document: &Document) -> Vec<(Vec<String>, Option<String>)> {
    let shown = view(document, "en");
    check(document, &shown)
        .into_iter()
        .inspect(|finding| assert_eq!(finding.rule, PatternRule::TokenInInstance))
        .map(|finding| {
            (
                finding.elements,
                finding.argument.map(|(name, value)| {
                    assert_eq!(name, "tokens");
                    value
                }),
            )
        })
        .collect()
}

fn refusal(result: Result<sacm::edit::BatchMutation, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        Err(other) => panic!("refused by libSACM: {other:?}"),
        Ok(_) => panic!("removed"),
    }
}

#[test]
fn an_instance_names_its_pattern_its_version_and_its_element() {
    let (document, copy) = used(&["open_case"], true, "the command table");
    let shown = view(&document, "en");
    let open = node_saying(
        &shown,
        "open_case checks its arguments and acts only on the open case.",
    );
    let instance = instance_of(&document, &open.id, "en").expect("an instance");
    assert_eq!(instance.package, copy);
    assert_eq!(instance.name.as_deref(), Some("Argument over each command"));
    assert_eq!(
        instance.identifier.as_deref(),
        Some("argument-over-each-command")
    );
    assert_eq!(instance.version.as_deref(), Some("1.1"));
    assert_eq!(
        pattern_package_id(&document, &instance.element).as_deref(),
        Some(copy.as_str())
    );
    // The element as the copy's diagram draws it.
    assert_eq!(instance.element_identifier, "G2");
    let assumption = node_saying(
        &shown,
        "The interface reaches the shell by no other way than its commands.",
    );
    assert_eq!(
        instance_of(&document, &assumption.id, "en")
            .map(|instance| instance.element_identifier)
            .as_deref(),
        Some("A1")
    );
    // The Goal used on stands for a concrete top: no instance. Nor is the
    // copy's own element, nor a node of the case's own.
    let top = shown.nodes.iter().find(|node| node.identifier == "G1");
    assert_eq!(
        top.and_then(|top| instance_of(&document, &top.id, "en")),
        None
    );
    assert_eq!(instance_of(&document, &instance.element, "en"), None);
    // The strategy is concrete in the pattern: copied, not linked.
    let strategy = node_saying(&shown, "Argument over each command of the desktop shell.");
    assert_eq!(instance_of(&document, &strategy.id, "en"), None);
}

#[test]
fn a_use_leaves_no_token_and_a_token_typed_back_is_found() {
    let (mut document, _) = used(&["open_case", "save_case"], true, "the command table");
    assert_eq!(left(&document), []);
    let shown = view(&document, "en");
    let open = node_saying(
        &shown,
        "open_case checks its arguments and acts only on the open case.",
    )
    .id
    .clone();
    set_text(
        &mut document,
        &shown,
        &open,
        TextField::Statement,
        "{command} checks its arguments and acts only on the open case.",
        "en",
    )
    .expect("set");
    let document = round_trip(&document);
    assert_eq!(
        left(&document),
        [(vec![open], Some("{command}".to_owned()))]
    );
}

#[test]
fn a_value_that_is_a_token_of_the_pattern_is_found_in_every_instance_it_fills() {
    // `{command}` given as the list: C1 says "The commands {command} lists."
    let (document, _) = used(&["open_case"], false, "{command}");
    let shown = view(&document, "en");
    let list = node_saying(&shown, "The commands {command} lists.");
    assert_eq!(
        left(&document),
        [(vec![list.id.clone()], Some("{command}".to_owned()))]
    );
}

#[test]
fn a_token_its_pattern_does_not_declare_or_in_no_instance_is_plain_text() {
    let (mut document, _) = used(&["open_case"], true, "the command table");
    let shown = view(&document, "en");
    let open = node_saying(
        &shown,
        "open_case checks its arguments and acts only on the open case.",
    )
    .id
    .clone();
    let top = shown
        .nodes
        .iter()
        .find(|node| node.identifier == "G1")
        .map(|node| node.id.clone())
        .expect("G1");
    // A token the pattern does not declare, in an instance.
    set_text(
        &mut document,
        &shown,
        &open,
        TextField::Statement,
        "{verb} checks its arguments.",
        "en",
    )
    .expect("set");
    // A token the pattern declares, in the case's own Goal, which is no
    // instance: the pattern's top is concrete.
    let shown = view(&document, "en");
    set_text(
        &mut document,
        &shown,
        &top,
        TextField::Statement,
        "Every {command} is checked.",
        "en",
    )
    .expect("set");
    assert_eq!(left(&document), []);
}

#[test]
fn a_token_in_the_japanese_statement_or_the_name_of_an_instance_is_found() {
    let (mut document, _) = used(&["open_case"], true, "the command table");
    let shown = view(&document, "en");
    let threat = node_saying(&shown, "The threat model's entry for open_case.")
        .id
        .clone();
    set_text(
        &mut document,
        &shown,
        &threat,
        TextField::Statement,
        "{list} の脅威モデルの項目。",
        "ja",
    )
    .expect("set");
    let shown = view(&document, "en");
    set_text(
        &mut document,
        &shown,
        &threat,
        TextField::Name,
        "Threat entry for {command}",
        "en",
    )
    .expect("set");
    assert_eq!(
        left(&document),
        [(vec![threat], Some("{command} {list}".to_owned()))]
    );
}

#[test]
fn the_copy_is_not_removed_while_an_instance_names_it() {
    let (mut document, copy) = used(&["open_case"], true, "the command table");
    let before = document.clone();
    assert_eq!(
        pattern_removal(&document, &copy),
        Err(Refusal::PatternInUse)
    );
    assert_eq!(
        refusal(remove_pattern(&mut document, &copy)),
        Refusal::PatternInUse
    );
    assert_eq!(document, before);
    assert_eq!(Refusal::PatternInUse.code(), "AF-EDIT-106");
}

#[test]
fn the_copy_no_instance_names_is_removed_whole() {
    // Nothing built that names the copy: no command, no assumption.
    let (mut document, copy) = used(&[], false, "the command table");
    let shown = view(&document, "en");
    assert_eq!(pattern_removal(&document, &copy), Ok(()));
    let mutation = remove_pattern(&mut document, &copy).expect("removed");
    assert!(
        mutation
            .deleted_ids()
            .iter()
            .any(|id| id.as_str() == copy.as_str())
    );
    assert!(pattern_packages(&document).is_empty());
    let document = round_trip(&document);
    // The case is as it was.
    assert_eq!(view(&document, "en").nodes, shown.nodes);
}

#[test]
fn an_instance_removed_frees_the_copy() {
    let (mut document, copy) = used(&["open_case"], true, "the command table");
    let instances: Vec<String> = document
        .elements()
        .filter(|element| {
            element.abstract_form().is_some()
                && pattern_package_id(&document, element.id().as_str()).is_none()
        })
        .map(|element| element.id().as_str().to_owned())
        .collect();
    assert!(!instances.is_empty());
    for id in &instances {
        edit::apply(
            &mut document,
            SetReferences::clear(id.as_str(), ReferenceEnd::AbstractForm),
        )
        .expect("cleared");
    }
    remove_pattern(&mut document, &copy).expect("removed");
    round_trip(&document);
}

#[test]
fn what_is_no_pattern_package_is_not_removed_as_one() {
    let (mut document, copy) = used(&[], false, "the command table");
    let root = document
        .roots()
        .next()
        .map(|root| root.id().as_str().to_owned())
        .expect("a root");
    // A package inside the copy is the copy's, not a copy.
    let inner = document
        .get(&copy)
        .and_then(|copy| copy.children().find(|child| child.kind().is_package()))
        .map(|inner| inner.id().as_str().to_owned())
        .expect("a package in the copy");
    let before = document.clone();
    for id in [root.as_str(), inner.as_str(), "nothing"] {
        assert_eq!(
            refusal(remove_pattern(&mut document, id)),
            Refusal::NotAPatternPackage,
            "{id}"
        );
    }
    assert_eq!(document, before);
    assert_eq!(Refusal::NotAPatternPackage.code(), "AF-EDIT-107");
}

/// `pattern-use.sacm.xmi` with its top, G1, uninstantiated: a use links
/// the Goal it is made on to the copy's top by `abstractForm` (TP12).
fn uninstantiated_top() -> Document {
    let mut pattern = sample("pattern-use.sacm.xmi");
    edit::apply(&mut pattern, SetFlag::new("G1", Flag::IsAbstract, true)).expect("setup");
    pattern
}

/// The SACM ids of the elements outside a pattern package that name an
/// element by `abstractForm`.
fn linked(document: &Document) -> Vec<String> {
    document
        .elements()
        .filter(|element| {
            element.abstract_form().is_some()
                && pattern_package_id(document, element.id().as_str()).is_none()
        })
        .map(|element| element.id().as_str().to_owned())
        .collect()
}

/// #880 (b): a Goal standing for the copy's uninstantiated top does not
/// keep the copy; the removal clears its `abstractForm` in the same batch.
/// Each Goal a use of the same copy linked is unlinked: the one the use was
/// made on and the one a use from the empty canvas added.
#[test]
fn the_goals_standing_for_an_uninstantiated_top_are_unlinked_with_the_copy() {
    let pattern = uninstantiated_top();
    let (mut document, copy) = used_of(&pattern, &[], false, "the command table");
    let shown = view(&document, "en");
    let g1 = shown
        .nodes
        .iter()
        .find(|node| node.identifier == "G1")
        .map(|node| node.id.clone())
        .expect("G1");
    // A second use, with no Goal: a new top-level Goal, the same copy.
    let request = PatternUse {
        pattern: &pattern,
        goal: None,
        package: None,
        values: &[("{list}".to_owned(), "the command table".to_owned())],
        balls: &[
            BallAnswer::Optional {
                element: "A1".to_owned(),
                within: Vec::new(),
                included: false,
            },
            BallAnswer::Many {
                element: "G2".to_owned(),
                within: Vec::new(),
                instances: Vec::new(),
            },
        ],
        choices: &[],
        take_statement: true,
        language: "en",
    };
    let added = use_pattern(&mut document, &shown, &request, "en")
        .expect("used again")
        .top;
    assert_eq!(pattern_packages(&document).len(), 1, "setup: one copy");
    let mut goals = vec![g1.clone(), added.clone()];
    goals.sort();
    let mut standing = linked(&document);
    standing.sort();
    assert_eq!(standing, goals, "setup: both stand for the top");
    let shown = view(&document, "en");

    assert_eq!(pattern_removal(&document, &copy), Ok(()));
    let mutation = remove_pattern(&mut document, &copy).expect("removed");
    for goal in &goals {
        assert!(
            mutation
                .changed_ids()
                .iter()
                .any(|id| id.as_str() == goal.as_str()),
            "{goal} changed"
        );
        assert_eq!(
            document
                .get(goal)
                .map(|goal| goal.abstract_form().is_none()),
            Some(true),
            "{goal} unlinked"
        );
    }
    assert!(pattern_packages(&document).is_empty());
    let document = round_trip(&document);
    assert!(linked(&document).is_empty());
    // The case is as it was: the same nodes, the same texts.
    assert_eq!(view(&document, "en").nodes, shown.nodes);
}

/// #880 (b) unlinks the Goal standing for the top alone: another instance
/// still keeps the copy, and nothing is unlinked.
#[test]
fn another_instance_keeps_the_copy_whose_top_a_goal_stands_for() {
    let (mut document, copy) = used_of(&uninstantiated_top(), &["open_case"], true, "the table");
    assert!(linked(&document).len() > 1, "setup: instances besides G1");
    let before = document.clone();
    assert_eq!(
        pattern_removal(&document, &copy),
        Err(Refusal::PatternInUse)
    );
    assert_eq!(
        refusal(remove_pattern(&mut document, &copy)),
        Refusal::PatternInUse
    );
    assert_eq!(document, before);
}

/// #880 (b) is about a Goal: an element of another kind naming the copy's
/// top by `abstractForm`, as a file from another tool may, still keeps it:
/// a Solution, an Assumption and a Justification.
#[test]
fn another_kind_naming_the_copys_top_keeps_it() {
    use sacm::edit::{CreateArtifactReference, CreateClaim, SetAssertionDeclaration};
    use sacm::model::AssertionDeclaration;
    for kind in ["solution", "assumption", "justification"] {
        let (mut document, copy) = used_of(&uninstantiated_top(), &[], false, "the table");
        let [g1] = linked(&document).try_into().expect("setup: G1 alone");
        let top = document
            .get(&g1)
            .and_then(|g1| g1.abstract_form())
            .map(|top| top.as_str().to_owned())
            .expect("setup: G1's form");
        // Beside G1, in its package.
        let package = document
            .get(&g1)
            .and_then(|g1| g1.parent())
            .map(|package| package.id().as_str().to_owned())
            .expect("setup: G1's package");
        let holder = "other";
        edit::batch(&mut document, |tx| -> Result<(), edit::BatchError> {
            if kind == "solution" {
                tx.apply(CreateArtifactReference::new(package.as_str(), "Sn").with_id(holder))?;
            } else {
                tx.apply(CreateClaim::new(package.as_str(), "A or J").with_id(holder))?;
                let declaration = if kind == "assumption" {
                    AssertionDeclaration::Assumed
                } else {
                    AssertionDeclaration::Axiomatic
                };
                tx.apply(SetAssertionDeclaration::new(holder, declaration))?;
            }
            tx.apply(SetReferences::new(
                holder,
                ReferenceEnd::AbstractForm,
                [top.as_str()],
            ))?;
            Ok(())
        })
        .expect("setup");
        let before = document.clone();
        assert_eq!(
            pattern_removal(&document, &copy),
            Err(Refusal::PatternInUse),
            "{kind}"
        );
        assert_eq!(
            refusal(remove_pattern(&mut document, &copy)),
            Refusal::PatternInUse,
            "{kind}"
        );
        assert_eq!(document, before, "{kind}");
    }
}

/// #880 (b): with a Goal standing for the top, what refuses the removal
/// after the instances is still found before it is offered: XMI metadata
/// naming what the copy holds is AF-EDIT-089, not a removal that then fails.
#[test]
fn metadata_naming_the_copy_refuses_with_a_goal_standing_for_its_top() {
    let (document, copy) = used_of(&uninstantiated_top(), &[], false, "the table");
    let [g1] = linked(&document).try_into().expect("setup: G1 alone");
    let held = document
        .get(&g1)
        .and_then(|g1| g1.abstract_form())
        .map(|top| top.as_str().to_owned())
        .expect("setup: G1's form");
    let mut named = rewritten(&document, |text| {
        inserted(
            &text,
            &g1,
            &format!(r#"<xmi:Extension><xmi:Add addition="{held}"/></xmi:Extension>"#),
            false,
        )
    });
    assert_eq!(
        linked(&named),
        std::slice::from_ref(&g1),
        "setup: G1 still linked"
    );
    let before = named.clone();
    assert_eq!(
        pattern_removal(&named, &copy),
        Err(Refusal::NamedByMetadata)
    );
    assert_eq!(
        refusal(remove_pattern(&mut named, &copy)),
        Refusal::NamedByMetadata
    );
    assert_eq!(named, before);
}

#[test]
fn the_copy_another_reference_reaches_into_is_not_removed() {
    let (mut document, copy) = used(&[], false, "the command table");
    let shown = view(&document, "en");
    let top = shown
        .nodes
        .iter()
        .find(|node| node.identifier == "G1")
        .map(|node| node.id.clone())
        .expect("G1");
    let held = document
        .get(&copy)
        .and_then(|copy| {
            copy.descendants()
                .map(|(held, _)| held)
                .find(|held| held.kind() == sacm::model::ElementKind::Claim)
        })
        .map(|claim| claim.id().as_str().to_owned())
        .expect("a claim in the copy");
    // As a file from another tool may: a case element citing the copy's.
    edit::apply(
        &mut document,
        SetReferences::new(top.as_str(), ReferenceEnd::CitedElement, [held.as_str()]),
    )
    .expect("cited");
    let before = document.clone();
    assert_eq!(
        refusal(remove_pattern(&mut document, &copy)),
        Refusal::ModuleReferredTo
    );
    assert_eq!(document, before);
}

#[test]
fn an_abstract_element_naming_the_copys_is_another_reference_not_an_instance() {
    let (mut document, copy) = used(&[], false, "the command table");
    let top = view(&document, "en")
        .nodes
        .iter()
        .find(|node| node.identifier == "G1")
        .map(|node| node.id.clone())
        .expect("G1");
    let held = document
        .get(&copy)
        .and_then(|copy| {
            copy.descendants()
                .map(|(held, _)| held)
                .find(|held| held.kind() == sacm::model::ElementKind::Claim)
        })
        .map(|claim| claim.id().as_str().to_owned())
        .expect("a claim in the copy");
    // As a file from another tool may: an uninstantiated element of the
    // case naming the copy's by abstractForm, which shows as no instance.
    edit::batch(&mut document, |tx| -> Result<(), edit::BatchError> {
        tx.apply(SetFlag::new(top.as_str(), Flag::IsAbstract, true))?;
        tx.apply(SetReferences::new(
            top.as_str(),
            ReferenceEnd::AbstractForm,
            [held.as_str()],
        ))?;
        Ok(())
    })
    .expect("setup");
    assert_eq!(instance_of(&document, &top, "en"), None);
    assert_eq!(
        pattern_removal(&document, &copy),
        Err(Refusal::ModuleReferredTo)
    );
}

/// `document` written, with `change` made to the text, and read again.
fn rewritten(document: &Document, change: impl Fn(String) -> String) -> Document {
    let written = xmi::write(document, &WriteOptions::default()).expect("written");
    xmi::read(change(written).as_bytes(), &ReadOptions::default())
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .into_document()
}

/// The text with `insert` placed right after the start tag of the element
/// whose id is `id`, or in that tag when `attribute`.
fn inserted(text: &str, id: &str, insert: &str, attribute: bool) -> String {
    let at = text
        .find(&format!("xmi:id=\"{id}\""))
        .unwrap_or_else(|| panic!("setup: no {id}"));
    let end = at + text[at..].find('>').expect("setup: a tag");
    assert_ne!(&text[end - 1..end], "/", "setup: {id} holds something");
    let at = if attribute { end } else { end + 1 };
    format!("{}{insert}{}", &text[..at], &text[at..])
}

#[test]
fn the_copy_holding_what_is_not_read_is_not_removed() {
    let (document, copy) = used(&[], false, "the command table");
    let inner = document
        .get(&copy)
        .and_then(|copy| {
            copy.descendants()
                .map(|(held, _)| held)
                .find(|held| held.kind() == sacm::model::ElementKind::ArgumentPackage)
        })
        .map(|inner| inner.id().as_str().to_owned())
        .expect("an argument package in the copy");
    // A link to an element of another file, read as a proxy.
    let mut linked = rewritten(&document, |text| {
        inserted(
            &text,
            &inner,
            r#"<argumentElement href="other.sacm.xmi#g" />"#,
            false,
        )
    });
    assert!(
        linked
            .get(&inner)
            .is_some_and(|inner| !inner.proxies().is_empty()),
        "setup: the link is read as a proxy"
    );
    let before = linked.clone();
    assert_eq!(
        refusal(remove_pattern(&mut linked, &copy)),
        Refusal::PatternHoldsUnread
    );
    assert_eq!(linked, before);
    // Content libSACM keeps without reading it.
    let preserved = rewritten(&document, |text| {
        let text = text.replacen("xmlns:xmi=", "xmlns:v=\"urn:vendor\" xmlns:xmi=", 1);
        inserted(&text, &inner, r#" v:colour="red""#, true)
    });
    assert!(
        preserved
            .get(&inner)
            .is_some_and(|inner| inner.has_preserved_content()),
        "setup: the attribute is kept unread"
    );
    assert_eq!(
        pattern_removal(&preserved, &copy),
        Err(Refusal::PatternHoldsUnread)
    );
    assert_eq!(Refusal::PatternHoldsUnread.code(), "AF-EDIT-108");
}

/// #882: a module in a pattern's copy is no module of the case (R35), so no
/// contract module relates it (W71). The copy's G2 is published here, as
/// another tool could write it (a pattern with an interface is not used,
/// AF-EDIT-100), so the copy's module has an interface and would otherwise
/// take part; the case's own module publishes its G1 and takes part.
#[test]
fn a_module_in_the_copy_takes_no_part_in_a_contract_module() {
    use af_gsn::commands::{add_contract_module, contract_participants, set_public};
    let pattern = sample("pattern-use.sacm.xmi");
    let made = new_case("Shell case", "Main argument").expect("made");
    let mut document = made.document;
    let values = vec![("{list}".to_owned(), "the table".to_owned())];
    let balls = [
        BallAnswer::Optional {
            element: "A1".to_owned(),
            within: Vec::new(),
            included: false,
        },
        BallAnswer::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: vec![vec![("{command}".to_owned(), "open_case".to_owned())]],
        },
    ];
    let request = PatternUse {
        pattern: &pattern,
        goal: Some(&made.goal),
        package: None,
        values: &values,
        balls: &balls,
        choices: &[],
        take_statement: true,
        language: "en",
    };
    let shown = view(&document, "en");
    let copy = use_pattern(&mut document, &shown, &request, "en")
        .expect("built")
        .copy;
    let shown = view(&document, "en");
    set_public(&mut document, &shown, &made.goal, true).expect("published in the case");
    let drawn = af_gsn::view::pattern_view(&document, &copy, "en").expect("the copy's diagram");
    let top = drawn
        .nodes
        .iter()
        .find(|node| node.identifier == "G2")
        .expect("the copy's G2")
        .id
        .clone();
    set_public(&mut document, &drawn, &top, true).expect("published in the copy");
    let document = round_trip(&document);
    // The copy's module, with the interface its pattern's public G2 made.
    let held: Vec<String> = document
        .elements()
        .filter(|element| element.kind() == sacm::model::ElementKind::ArgumentPackage)
        .filter(|element| {
            pattern_package_id(&document, element.id().as_str()).as_deref() == Some(copy.as_str())
        })
        .map(|element| element.id().as_str().to_owned())
        .collect();
    assert_eq!(held.len(), 1, "{held:?}");
    let inside = &held[0];
    assert!(
        !af_gsn::interfaces::package_interfaces(&document, inside).is_empty(),
        "the copy's module has an interface"
    );
    // Only the case's own module is offered, and it can take part.
    let offered = contract_participants(&document);
    let offered: Vec<(&str, bool)> = offered
        .iter()
        .map(|participant| (participant.package.as_str(), participant.refusal.is_none()))
        .collect();
    let own = document
        .elements()
        .find(|element| {
            element.kind() == sacm::model::ElementKind::ArgumentPackage
                && pattern_package_id(&document, element.id().as_str()).is_none()
        })
        .expect("the case's module")
        .id()
        .as_str()
        .to_owned();
    assert_eq!(offered, [(own.as_str(), true)]);
    // Named all the same, it is refused as no module of the case, and the
    // document is as it was.
    let before = xmi::write(&document, &WriteOptions::default()).expect("written");
    let mut after = document.clone();
    for modules in [
        [own.as_str(), inside.as_str()],
        [inside.as_str(), own.as_str()],
    ] {
        match add_contract_module(&mut after, "K", &modules) {
            Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::NotAModule),
            other => panic!("not refused: {other:?}"),
        }
    }
    assert_eq!(
        xmi::write(&after, &WriteOptions::default()).expect("written"),
        before
    );
}

/// The case's own module and the copy's, in a case with the pattern used
/// on its G1, and a second module of the case beside the first: the case,
/// G1's SACM id, the case's second module and the copy's module.
fn with_a_second_module() -> (Document, String, String, String) {
    let (mut document, copy) = used(&["open_case"], true, "the table");
    let second = af_gsn::commands::add_module(&mut document, None, "Second")
        .expect("made")
        .element;
    let inside = document
        .elements()
        .find(|element| {
            element.kind() == sacm::model::ElementKind::ArgumentPackage
                && pattern_package_id(&document, element.id().as_str()).as_deref()
                    == Some(copy.as_str())
        })
        .expect("the copy's module")
        .id()
        .as_str()
        .to_owned();
    let shown = view(&document, "en");
    let goal = shown
        .nodes
        .iter()
        .find(|node| node.identifier == "G1")
        .expect("G1")
        .id
        .clone();
    (document, goal, second, inside)
}

/// #888: a module reference names no module in a pattern's copy (R35,
/// W68): named, it is refused as no module of the case, and the document
/// is as it was; a module of the case is named.
#[test]
fn a_module_reference_names_no_module_in_the_copy() {
    use af_gsn::commands::add_module_reference;
    let (document, goal, second, inside) = with_a_second_module();
    let shown = view(&document, "en");
    let before = xmi::write(&document, &WriteOptions::default()).expect("written");
    let mut after = document.clone();
    match add_module_reference(&mut after, &shown, &goal, &inside, true) {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::NotAModule),
        other => panic!("not refused: {other:?}"),
    }
    assert_eq!(
        xmi::write(&after, &WriteOptions::default()).expect("written"),
        before
    );
    add_module_reference(&mut after, &shown, &goal, &second, true).expect("a module of the case");
}

/// #888: Add Module Reference… is offered only where a module of the case
/// may be named: with the copy's the only other module, it is not (W68).
#[test]
fn a_module_reference_is_not_offered_for_the_copys_module_alone() {
    use af_gsn::commands::reference_choice;
    let (document, _) = used(&["open_case"], true, "the table");
    let shown = view(&document, "en");
    let goal = shown
        .nodes
        .iter()
        .find(|node| node.identifier == "G1")
        .expect("G1")
        .id
        .clone();
    let choice = reference_choice(&document, &shown, &goal);
    assert_eq!(choice.context_refusal, Some(Refusal::ReferenceNotElsewhere));
    // With a second module of the case, it is.
    let (document, goal, ..) = with_a_second_module();
    let shown = view(&document, "en");
    assert_eq!(
        reference_choice(&document, &shown, &goal).context_refusal,
        None
    );
}

/// #888: the away element dialog lists the modules of the case, not the
/// copy's (R35, W60).
#[test]
fn the_away_dialog_lists_no_module_in_the_copy() {
    use af_gsn::commands::away_choices;
    let (document, goal, second, inside) = with_a_second_module();
    let shown = view(&document, "en");
    let listed: Vec<String> = away_choices(&document, &shown, &goal)
        .modules
        .into_iter()
        .map(|module| module.package)
        .collect();
    assert_eq!(listed, [second]);
    assert!(!listed.contains(&inside));
}

/// #1770: a token left in the description of a line made with an instance is
/// found, by the line's relationship; one its pattern does not declare is
/// plain text.
#[test]
fn issue_1770_a_token_left_in_a_lines_description_is_found() {
    let (mut document, _) = used(&["open_case"], true, "the table");
    let line = document
        .elements()
        .find(|element| {
            element.kind() == SacmKind::AssertedInference
                && pattern_package_id(&document, element.id().as_str()).is_none()
        })
        .map(|line| line.id().clone())
        .expect("a line");
    edit::apply(
        &mut document,
        CreateDescription::new(line.clone(), LangString::new("By {list} and {other}.")),
    )
    .expect("set");
    assert_eq!(
        left(&document),
        [(vec![line.as_str().to_owned()], Some("{list}".to_owned()))]
    );
}

/// #1770: a token left in the description an ACP shows (R17) of an instance
/// is found, as one in a node is.
#[test]
fn issue_1770_a_token_left_in_an_acps_description_is_found() {
    let (mut document, copy) = used(&["open_case"], true, "the table");
    let line = document
        .elements()
        .find(|element| {
            element.kind() == SacmKind::AssertedInference
                && pattern_package_id(&document, element.id().as_str()).is_none()
        })
        .map(|line| (line.id().clone(), line.parent().expect("held").id().clone()))
        .expect("a line");
    let form = document
        .get(&copy)
        .into_iter()
        .flat_map(|copy| copy.descendants())
        .map(|(element, _)| element)
        .find(|element| element.kind() == SacmKind::Claim && element.is_abstract())
        .map(|element| element.id().clone())
        .expect("an uninstantiated claim");
    let made = edit::apply(
        &mut document,
        CreateClaim::new(line.1, LangString::new("ACP1")),
    )
    .expect("setup");
    let claim = made.created_ids()[0].clone();
    edit::batch(&mut document, |tx| {
        tx.apply(CreateDescription::new(
            claim.clone(),
            LangString::new("Confidence rests on {list}."),
        ))?;
        tx.apply(sacm::edit::CreateTaggedValue::new(
            claim.clone(),
            LangString::new(af_gsn::view::ACP_KEY),
            LangString::new("description"),
        ))?;
        tx.apply(SetReferences::new(
            claim.clone(),
            ReferenceEnd::AbstractForm,
            [form],
        ))?;
        tx.apply(SetReferences::new(
            line.0,
            ReferenceEnd::MetaClaim,
            [claim.clone()],
        ))?;
        Ok::<_, edit::BatchError>(())
    })
    .expect("setup");
    let shown = view(&document, "en");
    assert_eq!(shown.descriptions.len(), 1, "setup: drawn as a description");
    assert_eq!(
        left(&document),
        [(vec![claim.as_str().to_owned()], Some("{list}".to_owned()))]
    );
}

/// `document` with one more element at the top of the argument of the
/// pattern package `copy`.
fn with_second_top(
    document: &Document,
    copy: &str,
    kind: SacmKind,
    uninstantiated: bool,
) -> Document {
    let mut document = document.clone();
    let argument = document
        .get(copy)
        .into_iter()
        .flat_map(|copy| copy.children())
        .find(|child| child.kind() == SacmKind::ArgumentPackage)
        .map(|package| package.id().clone())
        .expect("the copy's argument");
    let name = LangString::new("SecondTop");
    let made = if kind == SacmKind::Claim {
        edit::apply(&mut document, CreateClaim::new(argument, name))
    } else {
        edit::apply(&mut document, CreateArgumentReasoning::new(argument, name))
    }
    .expect("setup");
    let second = made.created_ids()[0].clone();
    if uninstantiated {
        edit::apply(&mut document, SetFlag::new(second, Flag::IsAbstract, true)).expect("setup");
    }
    document
}

/// #1770: of a pattern package with several tops, uninstantiated or not, a
/// Goal naming one is an instance as any: the package is kept, and no link
/// is cleared. With no Goal naming one, it goes.
#[test]
fn issue_1770_a_copy_with_several_tops_keeps_the_goals_that_name_one() {
    let (one, copy) = used_of(&uninstantiated_top(), &[], false, "the table");
    assert_eq!(pattern_removal(&one, &copy), Ok(()));
    for (kind, uninstantiated) in [
        (SacmKind::Claim, true),
        (SacmKind::Claim, false),
        (SacmKind::ArgumentReasoning, false),
    ] {
        let mut document = with_second_top(&one, &copy, kind, uninstantiated);
        assert_eq!(
            pattern_removal(&document, &copy),
            Err(Refusal::PatternInUse),
            "{kind:?} {uninstantiated}"
        );
        let before = document.clone();
        assert_eq!(
            refusal(remove_pattern(&mut document, &copy)),
            Refusal::PatternInUse
        );
        assert_eq!(document, before);
        // The Goal taken off it.
        let named: Vec<_> = document
            .elements()
            .filter(|element| {
                pattern_package_id(&document, element.id().as_str()).is_none()
                    && !element.references(ReferenceEnd::AbstractForm).is_empty()
            })
            .map(|element| element.id().clone())
            .collect();
        for goal in named {
            edit::apply(
                &mut document,
                SetReferences::clear(goal, ReferenceEnd::AbstractForm),
            )
            .expect("setup");
        }
        remove_pattern(&mut document, &copy).expect("removed");
    }
}

/// #1770: the one top of a package that is no Goal is no top to stand for:
/// a Goal naming it is an instance as any.
#[test]
fn issue_1770_a_top_that_is_no_goal_keeps_the_goal_that_names_it() {
    let (mut document, copy) = used_of(&uninstantiated_top(), &[], false, "the table");
    let top = document
        .elements()
        .find(|element| {
            pattern_package_id(&document, element.id().as_str()).is_none()
                && !element.references(ReferenceEnd::AbstractForm).is_empty()
        })
        .map(|goal| goal.references(ReferenceEnd::AbstractForm)[0].clone())
        .expect("the goal's");
    edit::apply(
        &mut document,
        SetAssertionDeclaration::new(top, AssertionDeclaration::Assumed),
    )
    .expect("setup");
    assert_eq!(
        pattern_removal(&document, &copy),
        Err(Refusal::PatternInUse)
    );
}
