//! RB8: cases the editor made itself, which must rebuild with no gap before
//! a sample's result is trusted. No saved output of the browser flows
//! `ui/e2e/new-case.spec.ts` and `ui/e2e/contract-module-edit.spec.ts` is
//! kept, so each is made here as those flows make it, by the same commands
//! the interface issues, from File ▸ New case, and saved and read again as
//! Save and Open would: the new-case flow built out into an argument of
//! every core kind, and the contract-module flow made from an empty case
//! (two modules, what each publishes, a contract module between them and
//! its away elements), where the browser flow starts from
//! `contract.sacm.xmi`.

use std::collections::BTreeSet;

use af_gsn::ElementKind;
use af_gsn::commands::TextField;
use af_gsn::view;
use af_session::{Command, Session};
use sacm::model::{Document, ElementKind as SacmKind};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

use crate::texts::ENGLISH;
use crate::{NEW_CASE_NAME, NEW_MODULE_NAME};

struct Maker {
    session: Session,
}

impl Maker {
    fn new() -> (Self, String, String) {
        let new = match af_gsn::commands::new_case(NEW_CASE_NAME, NEW_MODULE_NAME) {
            Ok(new) => new,
            Err(error) => panic!("a new case is always made: {error}"),
        };
        let package = new
            .document
            .elements()
            .find(|element| element.kind() == SacmKind::ArgumentPackage)
            .map(|element| element.id().as_str().to_owned())
            .unwrap_or_default();
        (
            Self {
                session: Session::new(new.document, 1),
            },
            new.goal,
            package,
        )
    }

    fn drawn(&self) -> BTreeSet<String> {
        view::view(self.session.document(), ENGLISH)
            .nodes
            .into_iter()
            .map(|node| node.id)
            .collect()
    }

    /// Runs `command`, which the interface issues; answers the node it made,
    /// or else the first element it created.
    fn run(&mut self, command: Command) -> String {
        let before = self.drawn();
        let record = match self.session.run(&command, ENGLISH) {
            Ok(Some(record)) => record,
            other => panic!("{command:?}: {other:?}"),
        };
        self.drawn()
            .into_iter()
            .find(|id| !before.contains(id))
            .or_else(|| record.created.first().cloned())
            .unwrap_or_default()
    }

    fn add(&mut self, parent: &str, kind: ElementKind) -> String {
        self.run(Command::Add {
            parent: Some(parent.to_owned()),
            kind,
            package: None,
        })
    }

    fn text(&mut self, element: &str, field: TextField, text: &str, language: &str) {
        self.run(Command::SetText {
            element: element.to_owned(),
            field,
            text: text.to_owned(),
            language: language.to_owned(),
        });
    }

    /// The case, saved and read again.
    fn saved(self) -> Document {
        let text = match xmi::write(self.session.document(), &WriteOptions::default()) {
            Ok(text) => text,
            Err(error) => panic!("saved: {error}"),
        };
        match xmi::read(
            text.as_bytes(),
            &ReadOptions::default().with_mode(Mode::Strict),
        ) {
            Ok(output) => output.into_document(),
            Err(error) => panic!("opened again: {error:?}"),
        }
    }
}

/// The new-case flow: File ▸ New case, G1 given its texts in English and
/// Japanese, a Strategy under it with two Goals, a context, an assumption,
/// a justification, a solution, an undeveloped Goal, a second parent, and
/// the case and its module renamed.
pub fn new_case() -> Document {
    let (mut maker, g1, package) = Maker::new();
    maker.text(&g1, TextField::Name, "VehicleSafe", ENGLISH);
    maker.text(
        &g1,
        TextField::Statement,
        "The vehicle is acceptably safe.",
        ENGLISH,
    );
    maker.text(&g1, TextField::Statement, "車両は十分に安全である。", "ja");
    let c1 = maker.add(&g1, ElementKind::Context);
    maker.text(&c1, TextField::Statement, "Public roads.", ENGLISH);
    let s1 = maker.add(&g1, ElementKind::Strategy);
    maker.text(
        &s1,
        TextField::Statement,
        "Argument over each hazard.",
        ENGLISH,
    );
    let j1 = maker.add(&s1, ElementKind::Justification);
    maker.text(
        &j1,
        TextField::Statement,
        "The hazards are complete.",
        ENGLISH,
    );
    let g2 = maker.add(&s1, ElementKind::Goal);
    maker.text(
        &g2,
        TextField::Statement,
        "Hazard H1 is mitigated.",
        ENGLISH,
    );
    let g3 = maker.add(&s1, ElementKind::Goal);
    maker.text(
        &g3,
        TextField::Statement,
        "Hazard H2 is mitigated.",
        ENGLISH,
    );
    maker.text(&g3, TextField::Identifier, "G7", ENGLISH);
    let a1 = maker.add(&g2, ElementKind::Assumption);
    maker.text(
        &a1,
        TextField::Statement,
        "The driver is attentive.",
        ENGLISH,
    );
    let sn1 = maker.add(&g2, ElementKind::Solution);
    maker.text(&sn1, TextField::Statement, "Brake test report.", ENGLISH);
    maker.run(Command::SetUndeveloped {
        element: g3.clone(),
        undeveloped: true,
    });
    // The context of G2 too: a second parent (W47).
    maker.run(Command::Connect {
        element: c1,
        to: g2,
        as_context: None,
    });
    maker.run(Command::RenameModule {
        element: package,
        name: "Vehicle argument".to_owned(),
    });
    let root = maker
        .session
        .document()
        .roots()
        .next()
        .map(|root| root.id().as_str().to_owned())
        .unwrap_or_default();
    maker.run(Command::SetCaseName {
        element: root,
        name: "Vehicle".to_owned(),
        language: None,
    });
    maker.saved()
}

/// The contract-module flow, from an empty case: two modules, each with a
/// top Goal; the Braking module's Goal and context made public, and the
/// Vehicle module's Goal; a contract module between the two, its top away
/// goal citing the Vehicle Goal, and under it an away goal and an away
/// context citing what the Braking module publishes.
pub fn contract_module() -> Document {
    let (mut maker, g1, vehicle) = Maker::new();
    maker.text(
        &g1,
        TextField::Statement,
        "The vehicle stops safely.",
        ENGLISH,
    );
    maker.run(Command::RenameModule {
        element: vehicle,
        name: "Vehicle".to_owned(),
    });
    let braking = maker.run(Command::AddModule {
        beside: None,
        name: "Braking".to_owned(),
    });
    let bg1 = maker.run(Command::Add {
        parent: None,
        kind: ElementKind::Goal,
        package: Some(braking.clone()),
    });
    maker.text(&bg1, TextField::Identifier, "BG1", ENGLISH);
    maker.text(&bg1, TextField::Statement, "Braking is safe.", ENGLISH);
    let bc1 = maker.add(&bg1, ElementKind::Context);
    maker.text(&bc1, TextField::Identifier, "BC1", ENGLISH);
    maker.text(&bc1, TextField::Statement, "Dry and wet roads.", ENGLISH);
    for element in [&g1, &bg1, &bc1] {
        maker.run(Command::SetPublic {
            element: element.clone(),
            public: true,
            module: None,
        });
    }
    let vehicle = view::argument_package_of(maker.session.document(), &g1).unwrap_or_default();
    let contract = maker.run(Command::AddContractModule {
        name: "Braking supply".to_owned(),
        participants: vec![vehicle, braking],
    });
    let top = maker.run(Command::AddAway {
        parent: contract,
        kind: ElementKind::Goal,
        cites: g1,
        as_context: false,
        module: None,
    });
    maker.run(Command::AddAway {
        parent: top.clone(),
        kind: ElementKind::Goal,
        cites: bg1,
        as_context: false,
        module: None,
    });
    maker.run(Command::AddAway {
        parent: top,
        kind: ElementKind::Context,
        cites: bc1,
        as_context: false,
        module: None,
    });
    maker.saved()
}

/// The relationship of the line the view draws from `from` to `to`.
fn line(document: &Document, from: &str, to: &str) -> String {
    view::view(document, ENGLISH)
        .edges
        .into_iter()
        .find(|edge| edge.from == from && edge.to == to)
        .map(|edge| edge.relationship)
        .unwrap_or_else(|| panic!("no line {from}>{to}"))
}

/// Challenges of lines (E5): a counter goal challenging the line from G1 to
/// its solution, counter evidence challenging that challenge's own line, and
/// the challenge's line marked defeated (DF1). A step that names a line
/// whose arrow points at another line is run as the others are.
pub fn challenges() -> Document {
    let (mut maker, g1, _) = Maker::new();
    maker.text(&g1, TextField::Statement, "The brakes are safe.", ENGLISH);
    let sn1 = maker.add(&g1, ElementKind::Solution);
    maker.text(&sn1, TextField::Statement, "Brake test report.", ENGLISH);
    let supported = line(maker.session.document(), &g1, &sn1);
    let cg1 = maker.run(Command::Challenge {
        at: supported.clone(),
        line: Some((g1, sn1)),
        kind: ElementKind::Goal,
    });
    maker.text(
        &cg1,
        TextField::Statement,
        "The test was on dry roads only.",
        ENGLISH,
    );
    let challenge = line(maker.session.document(), &cg1, &supported);
    let csn1 = maker.run(Command::Challenge {
        at: challenge.clone(),
        line: Some((cg1.clone(), supported.clone())),
        kind: ElementKind::Solution,
    });
    maker.text(
        &csn1,
        TextField::Statement,
        "Wet road test report.",
        ENGLISH,
    );
    maker.run(Command::SetDefeated {
        at: challenge,
        line: Some((cg1, supported)),
        defeated: true,
    });
    maker.saved()
}

/// RB8's cases, by name.
pub fn cases() -> Vec<(&'static str, Document)> {
    vec![
        ("editor-made: new case", new_case()),
        ("editor-made: contract module", contract_module()),
    ]
}
