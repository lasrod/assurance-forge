//! Where the evidence is: its locations, the artifacts it cites, and the
//! locations of a case saved to another folder.

use crate::Session;
use crate::command::{Command, Relinked};
use crate::record::ChangeRecord;
use af_gsn::view::View;
use af_registers::covers::{self, Covering};
use af_registers::edit as registers;
use af_registers::edit::LocationError;
use sacm::model::Document;

/// SF8: rewrites in `document` each `href` whose document part is a `from`
/// of `documents` to name its `to`, keeping its type and fragment, in every
/// end of every element, as one batch. `None` when there was none to
/// rewrite. A proxy's `href`, which no edit changes, is left as it is: the
/// shell checks the file written names no `from` any more.
///
/// # Errors
///
/// libSACM's refusal, as text.
pub fn relinked(
    document: &mut Document,
    documents: &[Relinked],
) -> Result<Option<sacm::edit::BatchMutation>, String> {
    use sacm::edit::SetReferences;
    use sacm::model::{Href, ReferenceEnd};
    let to = |href: &Href| -> Option<Result<Href, String>> {
        let relinked = documents.iter().find(|each| each.from == href.document())?;
        // The type, if any, before the URI reference, as written.
        let typed = &href.as_str()[..href.as_str().len() - href.uri().len()];
        Some(
            Href::new(&format!("{typed}{}#{}", relinked.to, href.fragment()))
                .map_err(|error| error.to_string()),
        )
    };
    let mut sets: Vec<SetReferences> = Vec::new();
    for element in document.elements() {
        for &end in ReferenceEnd::ALL {
            let hrefs = element.hrefs(end);
            if !hrefs.iter().any(|href| to(href).is_some()) {
                continue;
            }
            let rewritten = hrefs
                .iter()
                .map(|href| to(href).unwrap_or_else(|| Ok(href.clone())))
                .collect::<Result<Vec<_>, _>>()?;
            sets.push(
                SetReferences::new(element.id().clone(), end, element.references(end).to_vec())
                    .with_hrefs(rewritten),
            );
        }
    }
    if sets.is_empty() {
        return Ok(None);
    }
    sacm::edit::batch(document, |tx| -> Result<(), sacm::edit::BatchError> {
        for set in sets {
            tx.apply(set)?;
        }
        Ok(())
    })
    .map(Some)
    .map_err(|error| error.to_string())
}

impl Session {
    /// Sets the location of the evidence `evidence` (W45, W46). `None` when
    /// it was that already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`registers::set_location`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_evidence_location(
        &mut self,
        view: &View,
        evidence: &str,
        place: registers::Place<'_>,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, LocationError> {
        let before = self.document.clone();
        let set =
            registers::set_location(&mut self.document, view, evidence, place, text, language)?;
        let command = Command::SetEvidenceLocation {
            evidence: evidence.to_owned(),
            resource: place.resource.map(str::to_owned),
            new_package_name: place.new_package_name.to_owned(),
            new_package_language: place.new_package_language.map(str::to_owned),
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(set
            .map(|located| self.made(before, command, &located.mutation))
            .transpose()?)
    }

    /// Sets the name, the version, the date, the owner or the status of the
    /// `Artifact` the evidence `evidence` cites (W53, W112), a name in
    /// `language` (LG6). `None`
    /// when it was that already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`registers::set_artifact`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_evidence_artifact(
        &mut self,
        view: &View,
        evidence: &str,
        place: registers::ArtifactPlace<'_>,
        field: registers::ArtifactField,
        text: &str,
        language: Option<&str>,
    ) -> Result<Option<ChangeRecord>, LocationError> {
        let before = self.document.clone();
        // Only a name is in a language.
        let language = language.filter(|_| field == registers::ArtifactField::Name);
        let set = registers::set_artifact(
            &mut self.document,
            view,
            evidence,
            place,
            field,
            text,
            language,
        )?;
        let command = Command::SetEvidenceArtifact {
            evidence: evidence.to_owned(),
            artifact: place.artifact.map(str::to_owned),
            new_package_name: place.new_package_name.to_owned(),
            new_package_language: place.new_package_language.map(str::to_owned),
            field,
            text: text.to_owned(),
            language: language.map(str::to_owned),
        };
        Ok(set
            .map(|dated| self.made(before, command, &dated.mutation))
            .transpose()?)
    }

    /// The evidence `evidence` cites the `Artifact` or `Resource` `element`
    /// the file holds already (W101).
    ///
    /// # Errors
    ///
    /// What [`registers::cite`] refuses; the document and the revision are
    /// then unchanged.
    pub fn cite_evidence(
        &mut self,
        view: &View,
        evidence: &str,
        element: &str,
    ) -> Result<ChangeRecord, LocationError> {
        let before = self.document.clone();
        let citation = registers::cite(&mut self.document, view, evidence, element)?;
        let command = Command::CiteEvidence {
            evidence: evidence.to_owned(),
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &citation.mutation)?)
    }

    /// The report `covering.artifact` covers an input at a version, in place
    /// of any other version of it, or stops covering it (W106). `None` when
    /// it was so already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`covers::set_covers`] refuses; the document and the revision
    /// are then unchanged.
    pub fn set_covers(
        &mut self,
        covering: Covering<'_>,
    ) -> Result<Option<ChangeRecord>, LocationError> {
        let before = self.document.clone();
        let set = covers::set_covers(&mut self.document, covering)?;
        let command = Command::SetCovers {
            artifact: covering.artifact.to_owned(),
            key: covering.key.to_owned(),
            name: covering.name.map(str::to_owned),
            language: covering.language.map(str::to_owned),
            version: covering.version.map(str::to_owned),
        };
        Ok(set
            .map(|cover| self.made(before, command, &cover.mutation))
            .transpose()?)
    }

    /// The evidence `evidence` stops citing the `Artifact` or `Resource`
    /// `element`, which stays in the file (W104).
    ///
    /// # Errors
    ///
    /// What [`registers::stop_citing`] refuses; the document and the
    /// revision are then unchanged.
    pub fn stop_citing(
        &mut self,
        view: &View,
        evidence: &str,
        element: &str,
    ) -> Result<ChangeRecord, LocationError> {
        let before = self.document.clone();
        let uncited = registers::stop_citing(&mut self.document, view, evidence, element)?;
        let command = Command::StopCiting {
            evidence: evidence.to_owned(),
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &uncited.mutation)?)
    }

    /// Removes the `Resource` `resource`, which nothing cites, with what it
    /// holds (W52).
    ///
    /// # Errors
    ///
    /// What [`registers::remove_resource`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_resource(&mut self, resource: &str) -> Result<ChangeRecord, LocationError> {
        let before = self.document.clone();
        let mutation = registers::remove_resource(&mut self.document, resource)?;
        let command = Command::RemoveResource {
            resource: resource.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Removes the `Artifact` `artifact`, which nothing cites, with what it
    /// holds (W103, #1380).
    ///
    /// # Errors
    ///
    /// What [`registers::remove_artifact`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_artifact(&mut self, artifact: &str) -> Result<ChangeRecord, LocationError> {
        let before = self.document.clone();
        let mutation = registers::remove_artifact(&mut self.document, artifact)?;
        let command = Command::RemoveArtifact {
            artifact: artifact.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Rewrites each `href` of the document whose document part is one of
    /// `documents`' `from` to name its `to`, in every end that holds one, as
    /// one command undo takes back (module files plan SF8): what a save to
    /// another folder made, so that each still names the same file. `None`
    /// when none was rewritten: nothing is recorded.
    ///
    /// # Errors
    ///
    /// libSACM's refusal, as text; the document and the revision are then
    /// unchanged.
    pub fn relink(&mut self, documents: &[Relinked]) -> Result<Option<ChangeRecord>, String> {
        let before = self.document.clone();
        let mutation = match relinked(&mut self.document, documents) {
            Ok(Some(mutation)) => mutation,
            Ok(None) => return Ok(None),
            Err(error) => {
                self.document = before;
                return Err(error);
            }
        };
        let ids = |list: &[sacm::model::ElementId]| {
            list.iter()
                .map(|id| id.as_str().to_owned())
                .collect::<Vec<_>>()
        };
        let record = self.record(
            Command::Relink {
                documents: documents.to_vec(),
            },
            Vec::new(),
            ids(mutation.changed_ids()),
            Vec::new(),
        );
        Ok(Some(self.step(before, record)))
    }
}
