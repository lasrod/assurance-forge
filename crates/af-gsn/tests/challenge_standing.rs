//! How each challenge stands (`challenges`), over lines given by their ends.

use std::time::{Duration, Instant};

use af_gsn::challenges::challenges;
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

/// The challenge lines `lines`, each its challenger and what it challenges.
fn of_ends(lines: impl IntoIterator<Item = (String, String)>) -> View {
    let edges = lines.into_iter().enumerate().map(|(n, (from, to))| Edge {
        from,
        to,
        to_relationship: false,
        kind: EdgeKind::Challenge,
        relationship: format!("R{n}"),
        multiplicity: None,
        defeated: false,
    });
    View {
        edges: edges.collect(),
        ..View::default()
    }
}

/// How each line of `view` stands, and how long that took.
fn timed(view: &View) -> (Vec<(&str, &'static str)>, Duration) {
    let started = Instant::now();
    let all = standing(view);
    (all, started.elapsed())
}

/// Every line of `count` has its standing, in their order.
fn is_whole(all: &[(&str, &'static str)], count: usize, said: impl Fn(usize) -> &'static str) {
    assert_eq!(all.len(), count);
    for (n, (relationship, standing)) in all.iter().enumerate() {
        assert_eq!(*relationship, format!("R{n}"));
        assert_eq!(*standing, said(n), "R{n}");
    }
}

/// A long chain, in the order that settles last what is first: the last
/// stands, and every other from it back.
#[test]
fn a_long_chain_is_settled_whole() {
    let count = 20_000;
    let view = of_ends((0..count).map(|n| (format!("N{}", n + 1), format!("N{n}"))));
    let (all, took) = timed(&view);
    is_whole(&all, count, |n| {
        if (count - 1 - n).is_multiple_of(2) {
            "stands"
        } else {
            "answered"
        }
    });
    assert!(took < Duration::from_secs(10), "{took:?}");
}

/// Circles that hang together: each is a circle only once the one before it
/// has answered a third challenger in it. All of them at once would be
/// looked at again for each: more than a minute for these, in a debug build.
#[test]
fn circles_that_hang_together_are_each_settled_once() {
    let count = 8_000;
    let mut lines = Vec::new();
    for n in 0..count {
        let (a, b, x) = (format!("A{n}"), format!("B{n}"), format!("X{n}"));
        lines.push((a.clone(), b.clone()));
        lines.push((b, a.clone()));
        if n > 0 {
            lines.push((a.clone(), x.clone()));
            lines.push((x.clone(), a));
            lines.push((format!("A{}", n - 1), x));
        }
    }
    let total = lines.len();
    let view = of_ends(lines);
    let (all, took) = timed(&view);
    // The line from each X, the second of the three, is answered.
    is_whole(&all, total, |n| {
        if n >= 2 && (n - 2) % 5 == 3 {
            "answered"
        } else {
            "stands"
        }
    });
    assert!(took < Duration::from_secs(10), "{took:?}");
}
