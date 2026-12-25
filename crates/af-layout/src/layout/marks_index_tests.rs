//! #858: the assurance claim points and the balls placed through the index
//! of what is near each place tried, against every item read for every
//! place, as before it.

use std::fmt::Write as _;

use super::label_room_tests::{every_sample, fonts, with_balls, with_points};
use super::near::scan;
use super::{layout, layout_with, layout_within};
use crate::check::check;
use crate::copies::SharedLeaves;
use crate::text::Shaper;
use crate::work::Work;
use crate::{Cache, Style};
use af_gsn::view::{View, view};
use sacm::xmi::{self, Mode, ReadOptions};

/// The diagram as text: `Debug` writes each coordinate as the shortest
/// decimal that reads back as the same `f32`, so two texts are equal only
/// when every point is the same to the bit.
fn drawn(view: &View) -> String {
    let fonts = fonts();
    let wanting = std::cell::Cell::new(false);
    let shaper = Shaper::new(&fonts, &wanting);
    let mut cache = Cache::new();
    format!(
        "{:?}",
        layout(
            view,
            &shaper,
            Style::default(),
            &mut cache,
            &[],
            SharedLeaves::Copied
        )
    )
}

/// Lays `view` out through the index and with every item read, and asserts
/// that both draw the same, to the bit.
fn same_both_ways(name: &str, view: &View) {
    let indexed = drawn(view);
    let scanned = scan::with(|| drawn(view));
    assert!(
        indexed == scanned,
        "{name}: placed otherwise through the index"
    );
}

#[test]
fn every_sample_s_marks_are_placed_through_the_index_as_before_it() {
    for (name, plain) in every_sample() {
        let points = with_points(plain.clone());
        same_both_ways(&format!("{name} with balls"), &with_balls(points.clone()));
        same_both_ways(&format!("{name} with points"), &points);
        same_both_ways(&name, &plain);
    }
}

/// A tree of `goals` Goals, `fan` under the first, so its lines share a
/// wide band, and three under each other; a Context beside every fifth
/// Goal, a Solution under each leaf, and every seventh Solution also under
/// the Goal after its own, a line that places nothing and is routed.
fn generated(goals: usize, fan: usize) -> String {
    let mut body = String::new();
    let element = |body: &mut String, kind: &str, id: &str| {
        let _ = write!(
            body,
            r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"><name content="{id}"/><description xmi:id="d_{id}"><content><value lang="en" content="What {id} says, at some length so that it wraps."/></content></description></argumentElement>"#
        );
    };
    let mut relationship = 0;
    let mut relate = |body: &mut String, kind: &str, source: &str, target: &str| {
        relationship += 1;
        let _ = write!(
            body,
            r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="r{relationship}" source="{source}" target="{target}"><name content="r{relationship}"/></argumentElement>"#
        );
    };
    let parent = |i: usize| {
        if i <= fan { 0 } else { (i - fan - 1) / 3 + 1 }
    };
    let mut children = vec![0; goals];
    for i in 1..goals {
        children[parent(i)] += 1;
    }
    for i in 0..goals {
        element(&mut body, "Claim", &format!("G{i}"));
        if i > 0 {
            relate(
                &mut body,
                "AssertedInference",
                &format!("G{i}"),
                &format!("G{}", parent(i)),
            );
        }
        if i % 5 == 0 {
            element(&mut body, "ArtifactReference", &format!("C{i}"));
            relate(
                &mut body,
                "AssertedContext",
                &format!("C{i}"),
                &format!("G{i}"),
            );
        }
    }
    for i in (0..goals).filter(|&i| children[i] == 0) {
        element(&mut body, "ArtifactReference", &format!("Sn{i}"));
        relate(
            &mut body,
            "AssertedEvidence",
            &format!("Sn{i}"),
            &format!("G{i}"),
        );
        if i % 7 == 0 && i + 1 < goals {
            relate(
                &mut body,
                "AssertedEvidence",
                &format!("Sn{i}"),
                &format!("G{}", i + 1),
            );
        }
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="C"/>
  <argumentPackage xmi:id="p"><name content="P"/>{body}</argumentPackage>
</sacm:AssuranceCasePackage>"#
    )
}

#[test]
fn a_case_marked_on_most_lines_is_placed_through_the_index_as_before_it() {
    // The case of #858, small enough for a test build: a point on every
    // support line and a labelled ball on most, with a wide fan whose
    // labels find no clear place and ask for room above its row (#818).
    let bytes = generated(240, 24);
    let read = xmi::read(
        bytes.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let view = with_balls(with_points(view(read.document(), "en")));
    let balls = view
        .edges
        .iter()
        .filter(|edge| edge.multiplicity.is_some())
        .count();
    assert!(
        view.acps.len() >= 300 && balls >= 250,
        "setup: {} points, {balls} balls",
        view.acps.len()
    );
    same_both_ways("generated", &view);
    // Setup: without the room some labels find no clear place, so every
    // fallback is tried, and room is made.
    let fonts = fonts();
    let wanting = std::cell::Cell::new(false);
    let shaper = Shaper::new(&fonts, &wanting);
    let mut cache = Cache::new();
    let style = Style::default();
    let roomless = layout_with(&view, &shaper, style, &mut cache, &[], false);
    let placed: usize = roomless.edges.iter().map(|edge| edge.acps.len()).sum();
    assert_eq!(placed, view.acps.len(), "setup");
    let report = check(&roomless);
    assert!(
        !report.acp_label_overlaps.is_empty() || !report.acp_square_overlaps.is_empty(),
        "setup: every point found a clear place"
    );
    let roomy = layout_with(&view, &shaper, style, &mut cache, &[], true);
    assert!(roomy.nodes != roomless.nodes, "setup: no room made");

    // #1681: with a limit on the work, both parts stop at it, over all the
    // passes, and everything is still drawn.
    let enough = [Work::new(u64::MAX), Work::new(u64::MAX)];
    let whole = layout_within(&view, &shaper, style, &mut cache, &[], true, &enough);
    assert!(whole == roomy, "a limit not reached changes the drawing");
    let little = [
        Work::new(enough[0].spent() / 20),
        Work::new(enough[1].spent() / 20),
    ];
    let cut = layout_within(&view, &shaper, style, &mut cache, &[], true, &little);
    for (spent, all) in little.iter().zip(&enough) {
        assert!(
            spent.spent() < all.spent() / 5,
            "{} of {}",
            spent.spent(),
            all.spent()
        );
    }
    let drawn: usize = cut.edges.iter().map(|edge| edge.acps.len()).sum();
    assert_eq!(drawn, view.acps.len());
    assert_eq!(cut.nodes.len(), whole.nodes.len());
    assert_eq!(cut.edges.len(), whole.edges.len());
    assert!(cut.edges.iter().all(|edge| edge.points.len() >= 2));
}
