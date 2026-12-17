//! Connect Child… (W96) as a command of a list: the element connected is
//! what it gives first, made or reused (#1324), so a later command's name
//! for it means the away element either way.

use af_gsn::commands::Line;
use af_gsn::view::view;
use af_session::Session;
use sacm::xmi::{self, Mode, ReadOptions};

fn session() -> Session {
    let path = format!(
        "{}/../../testdata/sacm/modular-public.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => Session::new(output.into_document(), 1),
        Err(error) => panic!("setup: {error:?}"),
    }
}

#[test]
fn w96_the_away_element_connected_is_given_first_made_or_reused() {
    // Made: away_steering removed, SG1 is cited by a new away goal.
    let mut made = session();
    let shown = view(made.document(), "en");
    made.remove(&shown, "away_steering")
        .expect("setup: removed");
    let shown = view(made.document(), "en");
    let (connected, record) = made
        .connect_child(&shown, "G1", "SG1", Some(true))
        .expect("connected");
    assert_ne!(connected.element, "away_steering");
    assert_eq!(record.given.first(), Some(&connected.element));

    // Reused: its line removed, away_steering is joined to nothing and is
    // connected again; it is given first, and as many ids as a new one.
    let mut reused = session();
    let shown = view(reused.document(), "en");
    reused
        .remove_line(
            &shown,
            Line {
                relationship: "inf_vehicle",
                from: "G1",
                to: "away_steering",
            },
        )
        .expect("setup: line removed");
    let shown = view(reused.document(), "en");
    let (again, again_record) = reused
        .connect_child(&shown, "G1", "SG1", Some(true))
        .expect("connected");
    assert_eq!(again.element, "away_steering");
    assert_eq!(
        again_record.given.first().map(String::as_str),
        Some("away_steering")
    );
    assert_eq!(again_record.given.len(), record.given.len());
    // As a proposal's steps keep it.
    assert_eq!(
        reused.steps().last().map(|step| step.created.clone()),
        Some(again_record.given.clone())
    );
    assert_eq!(
        made.steps().last().map(|step| step.created.clone()),
        Some(record.given.clone())
    );
}
