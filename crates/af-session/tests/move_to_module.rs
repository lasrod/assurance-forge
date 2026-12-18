//! Move to Module… as one command (W105, #1359): one undo step, which
//! restores the document exactly; run again from its record, as a proposal
//! is; and refused with nothing recorded.

use af_gsn::view::{argument_package_of, view};
use af_session::{Command, RunError, Session};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn element(kind: &str, id: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/></argumentElement>"#
    )
}

/// `g1` of `p` supported by `g2`, which has the evidence `sn`; `q` holds
/// `h1`.
fn case() -> Document {
    let p = [
        element("Claim", "g1", ""),
        element("Claim", "g2", ""),
        element("ArtifactReference", "sn", ""),
        element("AssertedInference", "i1", r#" source="g2" target="g1""#),
        element("AssertedEvidence", "e1", r#" source="sn" target="g2""#),
    ]
    .concat();
    let q = element("Claim", "h1", "");
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>{p}</argumentPackage>
  <argumentPackage xmi:id="q"><name content="Q"/>{q}</argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .expect("read")
    .document()
    .clone()
}

#[test]
fn a_move_into_another_module_is_one_command_that_undo_restores_exactly() {
    let original = case();
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    let (moved, record) = session
        .move_to_module(&now, "g2", "q")
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(moved.nodes, ["g2", "sn"]);
    assert_eq!(session.revision(), 2);
    assert!(record.created.is_empty());
    assert!(record.deleted.is_empty());
    assert_eq!(
        record.command,
        Command::MoveToModule {
            element: "g2".to_owned(),
            module: "q".to_owned(),
        }
    );
    for id in ["g2", "sn", "i1", "e1"] {
        assert_eq!(
            argument_package_of(session.document(), id).as_deref(),
            Some("q"),
            "{id}"
        );
    }
    let after = session.document().clone();
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo did not restore it");
    assert!(session.undo().is_none(), "more than one step");
    assert!(session.redo().is_some());
    assert!(*session.document() == after);
    assert!(session.undo().is_some());
    // Run from its record, as a proposal is.
    let ran = session.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(*session.document() == after);
    // Moved again into the module it is in: refused, nothing recorded.
    let records = session.records().len();
    let revision = session.revision();
    let ran = session.run(&record.command, "en");
    assert!(
        matches!(ran, Err(RunError::Refused("AF-EDIT-019"))),
        "{ran:?}"
    );
    assert_eq!(session.records().len(), records);
    assert_eq!(session.revision(), revision);
    let json = serde_json::to_value(&record.command).expect("written");
    assert_eq!(
        json,
        serde_json::json!({"command": "moveToModule", "element": "g2", "module": "q"})
    );
}
