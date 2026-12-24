//! #818: the room made above a row for labels, against the layout without
//! it, which is the layout before #818.

use super::layout_with;
use crate::check::check;
use crate::model::{Diagram, Point};
use crate::text::{Fonts, Shaper};
use crate::{Cache, Style};
use af_gsn::view::{EdgeKind, Multiplicity, MultiplicityKind, View, view};
use sacm::xmi::{self, Mode, ReadOptions};
use std::collections::{HashMap, HashSet};

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

pub(super) fn fonts() -> Fonts {
    match Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    ) {
        Ok(fonts) => fonts,
        Err(error) => panic!("setup: {error:?}"),
    }
}

/// Every sample, in English and in Japanese.
pub(super) fn every_sample() -> Vec<(String, View)> {
    let dir = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("setup: {dir}: {error}"))
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".sacm.xmi"))
        .collect();
    names.sort();
    let mut views = Vec::new();
    for name in names {
        let bytes = testdata(&format!("sacm/{name}"));
        let read = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
            .or_else(|_| xmi::read(&bytes, &ReadOptions::default()))
            .unwrap_or_else(|error| panic!("setup: {name}: {error:?}"));
        for language in ["en", "ja"] {
            views.push((
                format!("{name} {language}"),
                view(read.document(), language),
            ));
        }
    }
    views
}

/// An assurance claim point on every support line, each its own.
pub(super) fn with_points(mut view: View) -> View {
    let lines: Vec<af_gsn::view::Edge> = view
        .edges
        .iter()
        .filter(|edge| !edge.to_relationship && edge.kind == EdgeKind::SupportedBy)
        .cloned()
        .collect();
    for (n, edge) in lines.into_iter().enumerate() {
        view.acps.push(af_gsn::view::Acp {
            description: false,
            relationship: edge.relationship,
            from: edge.from,
            to: edge.to,
            claim: format!("FORCED_ACP{n}"),
            label: format!("ACP{n}"),
            package: None,
        });
    }
    view
}

/// A labelled ball on every support line that is the one line reaching
/// its element, where the view would draw one (R18).
pub(super) fn with_balls(mut view: View) -> View {
    let reaching = |edge: &af_gsn::view::Edge| {
        !edge.to_relationship && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
    };
    let mut reached: HashMap<String, usize> = HashMap::new();
    for edge in view.edges.iter().filter(|edge| reaching(edge)) {
        *reached.entry(edge.to.clone()).or_default() += 1;
    }
    for edge in &mut view.edges {
        if reaching(edge) && edge.kind == EdgeKind::SupportedBy && reached[&edge.to] == 1 {
            edge.multiplicity = Some(Multiplicity {
                kind: MultiplicityKind::Many,
                label: Some("one per hazard (9)".to_owned()),
            });
        }
    }
    view
}

fn near(a: Point, b: Point, by: Point) -> bool {
    (a.x - b.x - by.x).abs() < 0.01 && (a.y - b.y - by.y).abs() < 0.01
}

/// #818 asks for room only where a label found no clear place, and tries a
/// point's square on the straight run into its node only after every place
/// along its line. So every point that found a clear place without the
/// room keeps it: on every sample, with its own marks, with a point on
/// every support line, and with balls too, each point the check passes
/// without the room is where it was, square and label, moved only with its
/// line where the room moved the line as a whole. A line the room made
/// longer is the only one whose points may move.
#[test]
fn e11_a_point_that_found_a_clear_place_keeps_it_when_room_is_made() {
    let fonts = fonts();
    let wanting = std::cell::Cell::new(false);
    let shaper = Shaper::new(&fonts, &wanting);
    let style = Style::default();
    let mut cache = Cache::new();
    let (mut compared, mut lengthened) = (0, 0);
    for (name, plain) in every_sample() {
        let views = [
            plain.clone(),
            with_points(plain.clone()),
            with_balls(with_points(plain)),
        ];
        for (variant, view) in views.iter().enumerate() {
            let at = format!("{name} variant {variant}");
            let before: Diagram = layout_with(view, &shaper, style, &mut cache, &[], false);
            let after: Diagram = layout_with(view, &shaper, style, &mut cache, &[], true);
            let report = check(&before);
            let crossed: HashSet<&str> = report
                .acp_label_overlaps
                .iter()
                .map(|overlap| overlap.claim.as_str())
                .chain(
                    report
                        .acp_square_overlaps
                        .iter()
                        .map(|overlap| overlap.claim.as_str()),
                )
                .collect();
            let moved = before.nodes != after.nodes;
            assert_eq!(before.edges.len(), after.edges.len(), "{at}");
            for (was, now) in before.edges.iter().zip(&after.edges) {
                assert_eq!(
                    (&was.relationship, &was.from, &was.to),
                    (&now.relationship, &now.from, &now.to),
                    "{at}"
                );
                if was.acps.is_empty() {
                    continue;
                }
                // The line where it was, or moved as a whole.
                let by = match (was.points.first(), now.points.first()) {
                    (Some(a), Some(b)) => Point {
                        x: b.x - a.x,
                        y: b.y - a.y,
                    },
                    _ => continue,
                };
                let same = was.points.len() == now.points.len()
                    && was
                        .points
                        .iter()
                        .zip(&now.points)
                        .all(|(a, b)| near(*b, *a, by));
                if !same {
                    assert!(
                        moved,
                        "{at}: {} -> {} changed, no node moved",
                        was.from, was.to
                    );
                    lengthened += 1;
                    continue;
                }
                assert_eq!(was.acps.len(), now.acps.len(), "{at}");
                for (a, b) in was.acps.iter().zip(&now.acps) {
                    if crossed.contains(a.claim.as_str()) {
                        continue;
                    }
                    let square = |r: crate::model::Rect| Point { x: r.x, y: r.y };
                    let label = |acp: &crate::model::AcpMark| Point {
                        x: acp.label.x,
                        y: acp.label.baseline,
                    };
                    assert!(
                        near(square(b.square), square(a.square), by)
                            && near(label(b), label(a), by),
                        "{at}: {} moved: {:?} {:?} -> {:?} {:?}",
                        a.claim,
                        a.square,
                        label(a),
                        b.square,
                        label(b)
                    );
                    compared += 1;
                }
            }
        }
    }
    // Setup: points compared, and lines the room made longer.
    assert!(compared > 2_000, "{compared}");
    assert!(lengthened > 0, "{lengthened}");
}
