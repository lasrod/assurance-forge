//! How each challenge stands (`challenges`), over lines given by their ends.

use std::time::{Duration, Instant};

use af_gsn::challenges::{Standing, challenges};
use af_gsn::view::{Edge, EdgeKind, View};

/// A view of the challenge lines `lines`, each its id, its challenger and
/// what it challenges, another of the lines or a node.
fn of(lines: &[(&str, &str, &str)]) -> View {
    let edges = lines.iter().map(|&(id, from, to)| Edge {
        from: from.to_owned(),
        to: to.to_owned(),
        to_relationship: lines.iter().any(|line| line.0 == to),
        kind: EdgeKind::Challenge,
        relationship: id.to_owned(),
        multiplicity: None,
        defeated: false,
    });
    View {
        edges: edges.collect(),
        ..View::default()
    }
}

fn standing(view: &View) -> Vec<(&str, &'static str)> {
    challenges(view)
        .into_iter()
        .map(|(edge, standing)| (edge.relationship.as_str(), standing.as_str()))
        .collect()
}

#[test]
fn a_challenge_is_answered_by_one_that_stands() {
    let mut view = of(&[("1", "X", "G"), ("2", "Y", "X"), ("3", "Z", "2")]);
    assert_eq!(
        standing(&view),
        [("1", "stands"), ("2", "answered"), ("3", "stands")]
    );
    view.edges[2].defeated = true;
    assert_eq!(
        standing(&view),
        [("1", "answered"), ("2", "stands"), ("3", "defeated")]
    );
}

/// None of a circle is answered by the circle, and what hangs on it is
/// settled from that.
#[test]
fn what_waits_for_a_circle_is_settled_after_it() {
    let view = of(&[
        ("1", "A", "B"),
        ("2", "B", "A"),
        ("3", "A", "X"),
        ("4", "X", "G"),
    ]);
    assert_eq!(
        standing(&view),
        [
            ("1", "stands"),
            ("2", "stands"),
            ("3", "stands"),
            ("4", "answered")
        ]
    );
    // And a circle one of which a challenge outside it answers is none.
    let view = of(&[("1", "A", "B"), ("2", "B", "A"), ("3", "C", "A")]);
    assert_eq!(
        standing(&view),
        [("1", "answered"), ("2", "stands"), ("3", "stands")]
    );
    // Two circles, the second waiting for the first: X, answered, answers
    // Y no more, and Y stands.
    let view = of(&[
        ("1", "X", "Y"),
        ("2", "Y", "X"),
        ("3", "A", "X"),
        ("4", "A", "B"),
        ("5", "B", "A"),
    ]);
    assert_eq!(
        standing(&view),
        [
            ("1", "answered"),
            ("2", "stands"),
            ("3", "stands"),
            ("4", "stands"),
            ("5", "stands")
        ]
    );
}

/// A long chain, in the order that settles last what is first, is read once.
#[test]
fn a_long_chain_is_read_in_a_moment() {
    let count = 20_000;
    let names: Vec<String> = (0..=count).map(|n| format!("N{n}")).collect();
    let edges = (0..count).map(|n| Edge {
        from: names[n + 1].clone(),
        to: names[n].clone(),
        to_relationship: false,
        kind: EdgeKind::Challenge,
        relationship: format!("R{n}"),
        multiplicity: None,
        defeated: false,
    });
    let view = View {
        edges: edges.collect(),
        ..View::default()
    };
    let started = Instant::now();
    let all = challenges(&view);
    assert!(started.elapsed() < Duration::from_secs(10), "not once");
    // The last stands, and every other from it back.
    for (n, (_, standing)) in all.into_iter().enumerate() {
        let stands = (count - 1 - n).is_multiple_of(2);
        assert_eq!(standing == Standing::Stands, stands, "{n}");
    }
}
