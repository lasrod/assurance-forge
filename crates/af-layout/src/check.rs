//! Checks of a laid-out diagram's geometry: what the layout promises, measured
//! on the render model itself.
//!
//! The tests, the gallery and anything else that judges a layout use this one
//! definition. It reads only the [`Diagram`], so it judges any geometry,
//! including geometry built by hand to be wrong.
//!
//! An edge that passes through a node it does not join is a defect the layout
//! must not produce. Two edges that cross are not: some arguments cannot be
//! drawn without crossings, so they are counted, not refused.

use crate::model::{Cross, Decorator, Diagram, DiagramEdge, DiagramNode, Point, Rect};

/// A line drawn through a node that is not one of its ends.
#[derive(Clone, Debug, PartialEq)]
pub struct Intersection {
    /// The SACM id of the relationship the line draws.
    pub relationship: String,
    /// The SACM id of the node it passes through.
    pub node: String,
}

/// A line of a node's text that reaches outside the node's shape, or out
/// of its part of an away element: the text above the compartment's line,
/// the module identifier below it.
#[derive(Clone, Debug, PartialEq)]
pub struct TextEscape {
    pub node: String,
    /// The line's index in [`DiagramNode::text`], or, from its length on,
    /// in the module identifier's lines of [`DiagramNode::away`].
    pub line: usize,
}

/// A ball of multiplicity or optionality, or its label, drawn over a node
/// or over an assurance claim point's square or label (E13).
#[derive(Clone, Debug, PartialEq)]
pub struct BallOverlap {
    /// The SACM id of the relationship whose line carries the ball.
    pub relationship: String,
    /// The SACM id of the node it is drawn over, or of the confidence
    /// `Claim` of the assurance claim point.
    pub node: String,
}

/// An assurance claim point's label (E11) crossed by a line, of another
/// relationship or of its own away from its square, or drawn over a node:
/// a line under the label runs through its text. Or its square or label
/// drawn over another assurance claim point's, but for two squares on one
/// line too short for them.
#[derive(Clone, Debug, PartialEq)]
pub struct AcpLabelOverlap {
    /// The SACM id of the confidence `Claim` of the assurance claim point.
    pub claim: String,
    /// The SACM id of the relationship whose line crosses the label, of
    /// the node it is drawn over, or of the other point's confidence
    /// `Claim`.
    pub other: String,
}

/// An assurance claim point's square (E11) crossed by the line of another
/// relationship: drawn where that line runs, as where lines from one node
/// share a stem, it marks that relationship too. The lines of its own
/// relationship, which it is about, may run through it.
#[derive(Clone, Debug, PartialEq)]
pub struct AcpSquareOverlap {
    /// The SACM id of the confidence `Claim` of the assurance claim point.
    pub claim: String,
    /// The SACM id of the relationship whose line crosses the square.
    pub relationship: String,
}

/// A ball's label (E13) crossed by a line, its own included: a line under
/// the label runs through its text.
#[derive(Clone, Debug, PartialEq)]
pub struct BallLabelCrossing {
    /// The SACM id of the relationship whose line carries the ball.
    pub relationship: String,
    /// The SACM id of the relationship whose line crosses the label.
    pub other: String,
}

/// A public decorator (R26) drawn over its node's text, its letter or its
/// away compartment, or across its outline: it is drawn wholly inside the
/// shape or wholly outside it.
#[derive(Clone, Debug, PartialEq)]
pub struct PublicOverlap {
    /// The SACM id of the node.
    pub node: String,
}

/// An off-diagram decorator (DX9 of the diagram export plan), its triangle
/// or its label, drawn over another node or crossed by a line.
#[derive(Clone, Debug, PartialEq)]
pub struct OffDiagramOverlap {
    /// The SACM id of the node that carries the decorator.
    pub node: String,
    /// The SACM id of the other node it is drawn over, or of the
    /// relationship whose line crosses it.
    pub other: String,
}

/// A choice's label (E14) drawn over another node or crossed by a line.
#[derive(Clone, Debug, PartialEq)]
pub struct ChoiceLabelOverlap {
    /// The SACM id of the choice.
    pub node: String,
    /// The SACM id of the other node it is drawn over, or of the
    /// relationship whose line crosses it.
    pub other: String,
}

/// A module or contract reference's tab (GSN v3 Table 1:4-1) that does not
/// adjoin its rectangle where the table draws it, lies outside the node's
/// bounds, or is drawn over the node's text.
#[derive(Clone, Debug, PartialEq)]
pub struct TabMisplaced {
    /// The SACM id of the node.
    pub node: String,
}

/// A to-be-supported-by-contract decorator (GSN v3 Table 1:4-1, R29) not
/// where the table draws it: centred immediately below a Goal, its first
/// tab's top on the Goal's bottom edge, the tabs of equal size adjoining
/// its body at the top left and the bottom right, inside the node's bounds;
/// or drawn on a node that is no Goal, more than once, or beside the
/// undeveloped decorator, which it excludes.
#[derive(Clone, Debug, PartialEq)]
pub struct ContractMisplaced {
    /// The SACM id of the node.
    pub node: String,
}

/// An interface connector (GSN v3 Table 1:4-3; contracts plan CA11) not
/// where the architecture view draws it: its square centred on its
/// symbol's top or bottom edge, inside the node's bounds, with a line
/// ending at it; its label inside the symbol, clear of the symbol's text,
/// its tabs and every other connector.
#[derive(Clone, Debug, PartialEq)]
pub struct ConnectorMisplaced {
    /// The SACM id of the node.
    pub node: String,
    /// The SACM ids of the interfaces it names.
    pub interfaces: Vec<String>,
}

/// GSN's defeated decorator (Tables 1:6-1 and 1:6-2; DF3, DF4) not where
/// it is drawn: on a node, more than one cross, or one whose ends are not
/// on the shape's outline or whose strokes do not cross at its centre; on
/// a line, a cross on an edge that is not its relationship's first, a
/// second cross for one relationship, or one not centred on its line, or
/// drawn over a node, an assurance claim point's square or label, a ball,
/// its label or another cross.
#[derive(Clone, Debug, PartialEq)]
pub struct CrossMisplaced {
    /// The SACM id of the node, or of the relationship whose line carries
    /// the cross.
    pub element: String,
}

/// What [`check`] found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    pub nodes: usize,
    pub edges: usize,
    /// Pairs of nodes whose drawn bounds share area, by SACM id.
    pub node_overlaps: Vec<(String, String)>,
    /// Lines through nodes that are not their ends.
    pub edge_node_intersections: Vec<Intersection>,
    /// Pairs of edges whose lines cross, each pair once. Not a defect by itself.
    pub edge_crossings: usize,
    pub text_escapes: Vec<TextEscape>,
    /// Balls and their labels drawn over a node, its marks included, or
    /// over an assurance claim point.
    pub ball_overlaps: Vec<BallOverlap>,
    /// Assurance claim points' labels crossed by a line or over a node.
    pub acp_label_overlaps: Vec<AcpLabelOverlap>,
    /// Assurance claim points' squares crossed by another relationship's
    /// line.
    pub acp_square_overlaps: Vec<AcpSquareOverlap>,
    /// Balls' labels crossed by a line.
    pub ball_label_crossings: Vec<BallLabelCrossing>,
    /// Public decorators over their node's text or across its outline.
    pub public_overlaps: Vec<PublicOverlap>,
    /// Off-diagram decorators drawn over another node or crossed by a line.
    pub off_diagram_overlaps: Vec<OffDiagramOverlap>,
    /// Choice labels drawn over another node or crossed by a line (E14).
    pub choice_label_overlaps: Vec<ChoiceLabelOverlap>,
    /// Reference tabs not where Table 1:4-1 draws them.
    pub tabs_misplaced: Vec<TabMisplaced>,
    /// To-be-supported-by-contract decorators not where Table 1:4-1 draws
    /// them.
    pub contracts_misplaced: Vec<ContractMisplaced>,
    /// Interface connectors not where the architecture view draws them.
    pub connectors_misplaced: Vec<ConnectorMisplaced>,
    /// Defeated decorators not where they are drawn.
    pub crosses_misplaced: Vec<CrossMisplaced>,
    /// Edges the layout placed nothing by ([`crate::Placement::None`]).
    pub unplaced_edges: usize,
    /// The total length of every edge's line, in CSS px.
    pub edge_length: f32,
    pub width: f32,
    pub height: f32,
}

impl Report {
    /// No overlap, no line through a node, no text outside its shape, no
    /// ball or label over a node or an assurance claim point, no ball's
    /// label crossed by a line, no assurance claim point's label crossed by
    /// a line or over a node, nor its square by another relationship's, no
    /// public decorator over its node's text or across its outline, no
    /// off-diagram decorator over another node or under a line, and every
    /// reference's tab and to-be-supported-by-contract decorator where
    /// Table 1:4-1 draws it.
    pub fn is_valid(&self) -> bool {
        self.node_overlaps.is_empty()
            && self.edge_node_intersections.is_empty()
            && self.text_escapes.is_empty()
            && self.ball_overlaps.is_empty()
            && self.acp_label_overlaps.is_empty()
            && self.acp_square_overlaps.is_empty()
            && self.ball_label_crossings.is_empty()
            && self.public_overlaps.is_empty()
            && self.off_diagram_overlaps.is_empty()
            && self.choice_label_overlaps.is_empty()
            && self.tabs_misplaced.is_empty()
            && self.contracts_misplaced.is_empty()
            && self.connectors_misplaced.is_empty()
            && self.crosses_misplaced.is_empty()
    }
}

/// Measures `diagram`'s geometry.
pub fn check(diagram: &Diagram) -> Report {
    let mut report = Report {
        nodes: diagram.nodes.len(),
        edges: diagram.edges.len(),
        width: diagram.bounds.width,
        height: diagram.bounds.height,
        ..Report::default()
    };

    for (i, a) in diagram.nodes.iter().enumerate() {
        for b in &diagram.nodes[i + 1..] {
            if a.bounds.overlaps(&b.bounds) {
                report.node_overlaps.push((a.id.clone(), b.id.clone()));
            }
        }
    }

    for node in &diagram.nodes {
        if !public_clear(node) {
            report.public_overlaps.push(PublicOverlap {
                node: node.id.clone(),
            });
        }
        if !tabs_placed(node) {
            report.tabs_misplaced.push(TabMisplaced {
                node: node.id.clone(),
            });
        }
        if !contract_placed(node) {
            report.contracts_misplaced.push(ContractMisplaced {
                node: node.id.clone(),
            });
        }
        if !node_cross_placed(node) {
            report.crosses_misplaced.push(CrossMisplaced {
                element: node.id.clone(),
            });
        }
    }
    for relationship in edge_crosses_misplaced(diagram) {
        report.crosses_misplaced.push(CrossMisplaced {
            element: relationship,
        });
    }

    for node in &diagram.nodes {
        // An away element's text is above its compartment's line, and its
        // module identifier and symbol below it, inside the shape.
        let divider = node.away.as_ref().map(|away| away.divider);
        for (index, line) in node.text.iter().enumerate() {
            let above = divider.is_none_or(|divider| line.baseline + line.size * 0.25 <= divider);
            if !text_inside(node, line) || !above {
                report.text_escapes.push(TextEscape {
                    node: node.id.clone(),
                    line: index,
                });
            }
        }
        let Some(away) = &node.away else {
            continue;
        };
        let bottom = node.shape.rect.bottom();
        let symbol = [away.tab, away.symbol].iter().all(|rect| {
            rect.y >= away.divider
                && rect.bottom() <= bottom
                && rect.x >= node.shape.rect.x
                && rect.right() <= node.shape.rect.right()
        });
        for (index, line) in away.label.iter().enumerate() {
            let below = line.baseline - line.size >= away.divider
                && line.baseline + line.size * 0.25 <= bottom;
            if !text_inside(node, line) || !below || !symbol {
                report.text_escapes.push(TextEscape {
                    node: node.id.clone(),
                    line: node.text.len() + index,
                });
            }
        }
    }

    let lines: Vec<Vec<Point>> = diagram.edges.iter().map(line).collect();
    for (edge, points) in diagram.edges.iter().zip(&lines) {
        if edge.placement == crate::Placement::None {
            report.unplaced_edges += 1;
        }
        report.edge_length += points
            .windows(2)
            .map(|pair| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y))
            .sum::<f32>();
        for node in &diagram.nodes {
            if node.is_end_of(edge) {
                continue;
            }
            if passes_through(points, &edge.bounds, node)
                || node
                    .shape
                    .tabs()
                    .iter()
                    .any(|tab| crosses_box(points, &edge.bounds, tab))
            {
                report.edge_node_intersections.push(Intersection {
                    relationship: edge.relationship.clone(),
                    node: node.id.clone(),
                });
            }
        }
    }

    for edge in &diagram.edges {
        let Some(ball) = &edge.multiplicity else {
            continue;
        };
        let mut drawn = vec![Rect {
            x: ball.centre.x - ball.radius,
            y: ball.centre.y - ball.radius,
            width: 2.0 * ball.radius,
            height: 2.0 * ball.radius,
        }];
        if let Some(label) = &ball.label {
            drawn.push(label.rough_box());
        }
        for node in &diagram.nodes {
            if drawn.iter().any(|rect| node.covered_by(rect)) {
                report.ball_overlaps.push(BallOverlap {
                    relationship: edge.relationship.clone(),
                    node: node.id.clone(),
                });
            }
        }
        for acp in diagram.edges.iter().flat_map(|other| &other.acps) {
            let marks = [acp.square, acp.label.rough_box()];
            if drawn
                .iter()
                .any(|rect| marks.iter().any(|mark| rect.overlaps(mark)))
            {
                report.ball_overlaps.push(BallOverlap {
                    relationship: edge.relationship.clone(),
                    node: acp.claim.clone(),
                });
            }
        }
        // Its label under no line, its own included.
        let Some(label) = ball.label.as_ref().map(crate::TextLine::rough_box) else {
            continue;
        };
        for (other, points) in diagram.edges.iter().zip(&lines) {
            if other.bounds.overlaps(&label) && crosses(points, &label) {
                report.ball_label_crossings.push(BallLabelCrossing {
                    relationship: edge.relationship.clone(),
                    other: other.relationship.clone(),
                });
            }
        }
    }

    // The assurance claim points' labels (E11): under no line and over no
    // node. The label sits beside its square, which is on its own line, so
    // its own line is measured too: it must not run back under the label.
    // Each point's square and label over no other point's; but two squares
    // on one line too short for them are drawn closer together than their
    // size, as the layout means them to be.
    let acps: Vec<(usize, &crate::model::AcpMark)> = diagram
        .edges
        .iter()
        .enumerate()
        .flat_map(|(index, edge)| edge.acps.iter().map(move |acp| (index, acp)))
        .collect();
    for (i, &(line_a, a)) in acps.iter().enumerate() {
        for &(line_b, b) in &acps[i + 1..] {
            let squares = line_a != line_b && a.square.overlaps(&b.square);
            let labels = a.label.rough_box().overlaps(&b.label.rough_box())
                || a.label.rough_box().overlaps(&b.square)
                || a.square.overlaps(&b.label.rough_box());
            if squares || labels {
                report.acp_label_overlaps.push(AcpLabelOverlap {
                    claim: a.claim.clone(),
                    other: b.claim.clone(),
                });
            }
        }
    }
    // Each point's square on its own relationship's lines only: no other
    // relationship's line runs through it.
    for &(own, acp) in &acps {
        let relationship = &diagram.edges[own].relationship;
        for (edge, points) in diagram.edges.iter().zip(&lines) {
            if edge.relationship != *relationship
                && edge.bounds.overlaps(&acp.square)
                && crosses(points, &acp.square)
            {
                report.acp_square_overlaps.push(AcpSquareOverlap {
                    claim: acp.claim.clone(),
                    relationship: edge.relationship.clone(),
                });
            }
        }
    }
    for (_, acp) in &acps {
        let label = acp.label.rough_box();
        for node in &diagram.nodes {
            if node.covered_by(&label) {
                report.acp_label_overlaps.push(AcpLabelOverlap {
                    claim: acp.claim.clone(),
                    other: node.id.clone(),
                });
            }
        }
        for (edge, points) in diagram.edges.iter().zip(&lines) {
            if edge.bounds.overlaps(&label) && crosses(points, &label) {
                report.acp_label_overlaps.push(AcpLabelOverlap {
                    claim: acp.claim.clone(),
                    other: edge.relationship.clone(),
                });
            }
        }
    }

    // The off-diagram decorators (DX9): the triangle and its label on no
    // other node, and under no line.
    for node in &diagram.nodes {
        for decorator in &node.decorators {
            let Decorator::OffDiagram {
                triangle, label, ..
            } = decorator
            else {
                continue;
            };
            let xs = triangle.map(|p| p.x);
            let ys = triangle.map(|p| p.y);
            let left = xs.iter().copied().fold(f32::INFINITY, f32::min);
            let top = ys.iter().copied().fold(f32::INFINITY, f32::min);
            let drawn = [
                Rect {
                    x: left,
                    y: top,
                    width: xs.iter().copied().fold(f32::NEG_INFINITY, f32::max) - left,
                    height: ys.iter().copied().fold(f32::NEG_INFINITY, f32::max) - top,
                },
                label.rough_box(),
            ];
            // Every other node, a shared leaf's other copies (#996) among
            // them, which have its id.
            for other in diagram
                .nodes
                .iter()
                .filter(|other| !std::ptr::eq(*other, node))
            {
                if drawn.iter().any(|rect| rect.overlaps(&other.bounds)) {
                    report.off_diagram_overlaps.push(OffDiagramOverlap {
                        node: node.id.clone(),
                        other: other.id.clone(),
                    });
                }
            }
            for (edge, points) in diagram.edges.iter().zip(&lines) {
                if drawn.iter().any(|rect| crosses(points, rect)) {
                    report.off_diagram_overlaps.push(OffDiagramOverlap {
                        node: node.id.clone(),
                        other: edge.relationship.clone(),
                    });
                }
            }
        }
    }

    // A choice's label (E14): on no other node, and under no line.
    for node in &diagram.nodes {
        for decorator in &node.decorators {
            let Decorator::ChoiceLabel { label } = decorator else {
                continue;
            };
            let drawn = label.rough_box();
            for other in diagram
                .nodes
                .iter()
                .filter(|other| !std::ptr::eq(*other, node))
            {
                if drawn.overlaps(&other.bounds) {
                    report.choice_label_overlaps.push(ChoiceLabelOverlap {
                        node: node.id.clone(),
                        other: other.id.clone(),
                    });
                }
            }
            for (edge, points) in diagram.edges.iter().zip(&lines) {
                if crosses(points, &drawn) {
                    report.choice_label_overlaps.push(ChoiceLabelOverlap {
                        node: node.id.clone(),
                        other: edge.relationship.clone(),
                    });
                }
            }
        }
    }

    // The interface connectors (CA11).
    let ends: Vec<Point> = diagram
        .edges
        .iter()
        .flat_map(|edge| {
            let first = edge.points.first().copied();
            let last = edge.points.last().copied();
            first
                .into_iter()
                .chain(last)
                .chain(std::iter::once(edge.head[0]))
                .chain(edge.heads.iter().map(|head| head.points[0]))
        })
        .collect();
    for node in &diagram.nodes {
        for decorator in &node.decorators {
            let Decorator::Connector {
                square,
                label,
                interfaces,
            } = decorator
            else {
                continue;
            };
            if !connector_placed(node, square, label, &ends) {
                report.connectors_misplaced.push(ConnectorMisplaced {
                    node: node.id.clone(),
                    interfaces: interfaces.clone(),
                });
            }
        }
    }

    for i in 0..lines.len() {
        for j in i + 1..lines.len() {
            if diagram.edges[i].bounds.overlaps(&diagram.edges[j].bounds)
                && lines_cross(&lines[i], &lines[j])
            {
                report.edge_crossings += 1;
            }
        }
    }
    report
}

/// Whether each public decorator of `node` is clear of its text, its
/// letter and its away compartment, inside its node's bounds, and wholly
/// inside or wholly outside its shape: sampled along its edges every pixel.
fn public_clear(node: &DiagramNode) -> bool {
    use crate::model::Decorator;
    let mut taken: Vec<Rect> = node.text.iter().map(crate::TextLine::rough_box).collect();
    for decorator in &node.decorators {
        if let Decorator::Letter {
            x, baseline, size, ..
        } = *decorator
        {
            taken.push(Rect {
                x,
                y: baseline - size,
                width: size,
                height: size * 1.25,
            });
        }
    }
    if let Some(away) = &node.away {
        taken.push(away.symbol);
        taken.push(away.tab);
        taken.extend(away.label.iter().map(crate::TextLine::rough_box));
    }
    node.decorators.iter().all(|decorator| {
        let Decorator::Public { symbol, tab } = *decorator else {
            return true;
        };
        let parts = [symbol, tab];
        let inside_bounds = parts.iter().all(|part| {
            part.x >= node.bounds.x
                && part.y >= node.bounds.y
                && part.right() <= node.bounds.right()
                && part.bottom() <= node.bounds.bottom()
        });
        let over = parts
            .iter()
            .any(|part| taken.iter().any(|other| part.overlaps(other)));
        let points: Vec<Point> = parts.iter().flat_map(|part| perimeter(*part)).collect();
        let all_in = points.iter().all(|point| within(node, *point, 0.01));
        let all_out = points.iter().all(|point| !within(node, *point, -0.5));
        inside_bounds && !over && (all_in || all_out)
    })
}

/// Whether a module or contract reference's tabs adjoin its rectangle as
/// Table 1:4-1 draws them: the first above its top left corner, a contract
/// reference's second below its bottom right; each no wider than the
/// rectangle, inside the node's bounds and clear of its text. True for any
/// other node.
fn tabs_placed(node: &DiagramNode) -> bool {
    use crate::model::ShapeKind;
    let tabs = node.shape.tabs();
    let expected = match node.shape.kind {
        ShapeKind::ModuleReference { .. } => 1,
        ShapeKind::ContractReference { .. } => 2,
        _ => return tabs.is_empty(),
    };
    let r = node.shape.rect;
    let near = |a: f32, b: f32| (a - b).abs() <= 0.01;
    let adjoins = |index: usize, tab: &Rect| {
        if index == 0 {
            near(tab.x, r.x) && near(tab.bottom(), r.y)
        } else {
            near(tab.right(), r.right()) && near(tab.y, r.bottom())
        }
    };
    tabs.len() == expected
        && tabs.iter().enumerate().all(|(index, tab)| {
            adjoins(index, tab)
                && tab.width > 0.0
                && tab.height > 0.0
                && tab.width < r.width
                && tab.x >= node.bounds.x
                && tab.y >= node.bounds.y
                && tab.right() <= node.bounds.right()
                && tab.bottom() <= node.bounds.bottom()
                && !node.text.iter().any(|line| line.rough_box().overlaps(tab))
        })
}

/// Whether the connector `square` with `label` is where the architecture
/// view draws it on `node` (CA11): the square centred on the rectangle's top
/// or bottom edge, within its width and the node's bounds, a line ending on
/// it (`ends`: every line's first and last point and every arrowhead's
/// tip); the label inside the rectangle, clear of the node's text, its
/// tabs, and the node's other connectors.
fn connector_placed(
    node: &DiagramNode,
    square: &Rect,
    label: &crate::TextLine,
    ends: &[Point],
) -> bool {
    let r = node.shape.rect;
    let near = |a: f32, b: f32| (a - b).abs() <= 0.01;
    let centre = square.centre();
    let on_edge = (near(centre.y, r.y) || near(centre.y, r.bottom()))
        && centre.x >= r.x
        && centre.x <= r.right();
    let b = node.bounds;
    let inside_bounds = square.x >= b.x - 0.01
        && square.y >= b.y - 0.01
        && square.right() <= b.right() + 0.01
        && square.bottom() <= b.bottom() + 0.01;
    let reached = ends.iter().any(|end| {
        end.x >= square.x - 1.0
            && end.x <= square.right() + 1.0
            && end.y >= square.y - 1.0
            && end.y <= square.bottom() + 1.0
    });
    let text = label.rough_box();
    let label_inside = text.x >= r.x - 0.01
        && text.right() <= r.right() + 0.01
        && text.y >= r.y - 0.01
        && text.bottom() <= r.bottom() + 0.01;
    let clear_of_text = !node
        .text
        .iter()
        .any(|line| line.rough_box().overlaps(&text));
    let clear_of_tabs = !node.shape.tabs().iter().any(|tab| tab.overlaps(&text));
    let clear_of_others = node.decorators.iter().all(|other| match other {
        Decorator::Connector {
            square: other_square,
            label: other_label,
            ..
        } if other_square != square => {
            !other_label.rough_box().overlaps(&text)
                && !other_square.overlaps(&text)
                && !other_square.overlaps(square)
        }
        _ => true,
    });
    on_edge
        && inside_bounds
        && reached
        && label_inside
        && clear_of_text
        && clear_of_tabs
        && clear_of_others
}

/// Whether `node`'s to-be-supported-by-contract decorator is where Table
/// 1:4-1 draws it: on a Goal with no undeveloped decorator, once, centred
/// below the shape's bottom, the first tab's top on it and its left on the
/// body's, the second tab's right on the body's and its top on the body's
/// bottom, the tabs of one size and narrower than the body, all inside the
/// node's bounds. True for a node with none.
fn contract_placed(node: &DiagramNode) -> bool {
    let marks: Vec<(Rect, [Rect; 2])> = node
        .decorators
        .iter()
        .filter_map(|decorator| match *decorator {
            Decorator::Contract { symbol, tabs } => Some((symbol, tabs)),
            _ => None,
        })
        .collect();
    let [(symbol, [first, second])] = marks.as_slice() else {
        return marks.is_empty();
    };
    let near = |a: f32, b: f32| (a - b).abs() <= 0.01;
    let r = node.shape.rect;
    let undeveloped = node
        .decorators
        .iter()
        .any(|decorator| matches!(decorator, Decorator::Undeveloped { .. }));
    let inside = [symbol, first, second].iter().all(|part| {
        part.x >= node.bounds.x
            && part.y >= node.bounds.y
            && part.right() <= node.bounds.right()
            && part.bottom() <= node.bounds.bottom()
            && part.width > 0.0
            && part.height > 0.0
    });
    node.kind == af_gsn::view::NodeKind::Goal
        && !undeveloped
        && inside
        && near(symbol.x + symbol.width / 2.0, r.x + r.width / 2.0)
        && near(first.y, r.bottom())
        && near(first.x, symbol.x)
        && near(first.bottom(), symbol.y)
        && near(second.right(), symbol.right())
        && near(second.y, symbol.bottom())
        && near(first.width, second.width)
        && near(first.height, second.height)
        && first.width < symbol.width
}

/// Whether a node's crosses are one at most, from corner to corner of its
/// shape: each stroke centred on the shape's centre, reaching its outline
/// at one end at least and not beyond it at either.
fn node_cross_placed(node: &DiagramNode) -> bool {
    let crosses: Vec<Cross> = node
        .decorators
        .iter()
        .filter_map(|decorator| match *decorator {
            Decorator::Defeated { cross } => Some(cross),
            _ => None,
        })
        .collect();
    let [cross] = crosses.as_slice() else {
        return crosses.is_empty();
    };
    let centre = node.shape.rect.centre();
    let [[a, b], [c, d]] = cross.strokes;
    let crossing = |p: Point, q: Point| {
        let middle = Point {
            x: (p.x + q.x) / 2.0,
            y: (p.y + q.y) / 2.0,
        };
        (middle.x - centre.x).hypot(middle.y - centre.y) <= 0.5
    };
    let within = |end: Point| {
        let on = node.shape.outline_point(end.x - centre.x, end.y - centre.y);
        (end.x - centre.x).hypot(end.y - centre.y) <= (on.x - centre.x).hypot(on.y - centre.y) + 0.5
    };
    let reaches = |p: Point, q: Point| {
        node.shape
            .outline_distance(p)
            .min(node.shape.outline_distance(q))
            <= 0.5
    };
    [a, b, c, d].into_iter().all(within)
        && reaches(a, b)
        && reaches(c, d)
        && crossing(a, b)
        && crossing(c, d)
}

/// The relationships whose crosses on a line are misplaced (DF4).
fn edge_crosses_misplaced(diagram: &Diagram) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut first: Vec<&str> = Vec::new();
    let mut crossed: Vec<&str> = Vec::new();
    for (index, edge) in diagram.edges.iter().enumerate() {
        let is_first = !first.contains(&edge.relationship.as_str());
        if is_first {
            first.push(edge.relationship.as_str());
        }
        let Some(cross) = edge.cross else {
            continue;
        };
        let twice = crossed.contains(&edge.relationship.as_str());
        crossed.push(edge.relationship.as_str());
        let centre = cross.centre();
        let on_line = line(edge)
            .windows(2)
            .any(|pair| distance_to_segment(centre, pair[0], pair[1]) <= 0.5);
        let area = cross.bounds();
        let over_node = diagram.nodes.iter().any(|node| node.covered_by(&area));
        let over_mark = diagram.edges.iter().enumerate().any(|(other, carrier)| {
            carrier
                .acps
                .iter()
                .any(|acp| area.overlaps(&acp.square) || area.overlaps(&acp.label.rough_box()))
                || carrier.multiplicity.as_ref().is_some_and(|ball| {
                    area.overlaps(&Rect {
                        x: ball.centre.x - ball.radius,
                        y: ball.centre.y - ball.radius,
                        width: 2.0 * ball.radius,
                        height: 2.0 * ball.radius,
                    }) || ball
                        .label
                        .as_ref()
                        .is_some_and(|label| area.overlaps(&label.rough_box()))
                })
                || (other != index
                    && carrier
                        .cross
                        .is_some_and(|another| area.overlaps(&another.bounds())))
        });
        if !is_first || twice || !on_line || over_node || over_mark {
            found.push(edge.relationship.clone());
        }
    }
    found
}

/// How far `point` is from the segment `a`–`b`.
fn distance_to_segment(point: Point, a: Point, b: Point) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 {
        (((point.x - a.x) * dx + (point.y - a.y) * dy) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (point.x - a.x - t * dx).hypot(point.y - a.y - t * dy)
}

/// Whether the line runs more than a pixel inside the box `area`.
fn crosses_box(points: &[Point], bounds: &Rect, area: &Rect) -> bool {
    let inner = Rect {
        x: area.x + 1.0,
        y: area.y + 1.0,
        width: (area.width - 2.0).max(0.0),
        height: (area.height - 2.0).max(0.0),
    };
    if !bounds.overlaps(&inner) {
        return false;
    }
    points.windows(2).any(|pair| {
        let (a, b) = (pair[0], pair[1]);
        let steps = (b.x - a.x).hypot(b.y - a.y).ceil().max(1.0) as usize;
        (0..=steps).any(|step| {
            let t = step as f32 / steps as f32;
            let (x, y) = (a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
            x > inner.x && x < inner.right() && y > inner.y && y < inner.bottom()
        })
    })
}

/// Points along the rectangle's edges, a pixel or less apart.
fn perimeter(rect: Rect) -> Vec<Point> {
    let along = |from: Point, to: Point| {
        let steps = (to.x - from.x).hypot(to.y - from.y).ceil().max(1.0) as usize;
        (0..=steps).map(move |step| {
            let t = step as f32 / steps as f32;
            Point {
                x: from.x + (to.x - from.x) * t,
                y: from.y + (to.y - from.y) * t,
            }
        })
    };
    let corners = [
        Point {
            x: rect.x,
            y: rect.y,
        },
        Point {
            x: rect.right(),
            y: rect.y,
        },
        Point {
            x: rect.right(),
            y: rect.bottom(),
        },
        Point {
            x: rect.x,
            y: rect.bottom(),
        },
    ];
    (0..4)
        .flat_map(|i| along(corners[i], corners[(i + 1) % 4]))
        .collect()
}

/// An edge's whole line: its points, and on to the arrowhead's tip.
pub(crate) fn line(edge: &DiagramEdge) -> Vec<Point> {
    let mut line = edge.points.clone();
    if line.last() != Some(&edge.head[0]) {
        line.push(edge.head[0]);
    }
    line
}

/// Whether the point is inside the node's shape, by the ray from its centre,
/// with `slack` px allowed outside (negative: required inside).
fn within(node: &DiagramNode, point: Point, slack: f32) -> bool {
    let c = node.shape.rect.centre();
    let (dx, dy) = (point.x - c.x, point.y - c.y);
    let on = node.shape.outline_point(dx, dy);
    dx.hypot(dy) <= (on.x - c.x).hypot(on.y - c.y) + slack
}

/// The line's box: from a little above the cap height to below the baseline,
/// as the tests have always measured it.
fn text_inside(node: &DiagramNode, line: &crate::TextLine) -> bool {
    let top = line.baseline - line.size;
    let bottom = line.baseline + line.size * 0.25;
    [
        Point { x: line.x, y: top },
        Point {
            x: line.x + line.width,
            y: top,
        },
        Point {
            x: line.x,
            y: bottom,
        },
        Point {
            x: line.x + line.width,
            y: bottom,
        },
    ]
    .into_iter()
    .all(|corner| within(node, corner, 0.01))
}

/// Whether the line runs inside the node by more than a pixel anywhere.
fn passes_through(points: &[Point], bounds: &Rect, node: &DiagramNode) -> bool {
    let r = node.shape.rect;
    let inner = Rect {
        x: r.x + 1.0,
        y: r.y + 1.0,
        width: (r.width - 2.0).max(0.0),
        height: (r.height - 2.0).max(0.0),
    };
    if !bounds.overlaps(&inner) {
        return false;
    }
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let segment = Rect {
            x: a.x.min(b.x),
            y: a.y.min(b.y),
            width: (a.x - b.x).abs(),
            height: (a.y - b.y).abs(),
        };
        // A level or upright segment has an empty box, which `overlaps`
        // never sees; widen it to a hair.
        let segment = Rect {
            x: segment.x - 0.01,
            y: segment.y - 0.01,
            width: segment.width + 0.02,
            height: segment.height + 0.02,
        };
        if !segment.overlaps(&inner) {
            continue;
        }
        let steps = (b.x - a.x).hypot(b.y - a.y).ceil().max(1.0) as usize;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let point = Point {
                x: a.x + (b.x - a.x) * t,
                y: a.y + (b.y - a.y) * t,
            };
            let inside_box = point.x > inner.x
                && point.x < inner.right()
                && point.y > inner.y
                && point.y < inner.bottom();
            if inside_box && within(node, point, -1.0) {
                return true;
            }
        }
    }
    false
}

/// Whether the line runs inside `rect` anywhere, sampled every pixel.
pub(crate) fn crosses(points: &[Point], rect: &Rect) -> bool {
    points.windows(2).any(|pair| {
        let (a, b) = (pair[0], pair[1]);
        // A segment wholly to one side of the box has no sample inside it.
        if a.x.max(b.x) <= rect.x
            || a.x.min(b.x) >= rect.right()
            || a.y.max(b.y) <= rect.y
            || a.y.min(b.y) >= rect.bottom()
        {
            return false;
        }
        let steps = (b.x - a.x).hypot(b.y - a.y).ceil().max(1.0) as usize;
        samples_near(a, b, rect, steps).any(|step| {
            let t = step as f32 / steps as f32;
            let (x, y) = (a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
            x > rect.x && x < rect.right() && y > rect.y && y < rect.bottom()
        })
    })
}

/// Which of the samples `0..=steps` along the segment from `a` to `b` may be
/// inside `rect`: those before and after are not, and there are as many as a
/// line past thousands of rows is long.
fn samples_near(a: Point, b: Point, rect: &Rect, steps: usize) -> std::ops::RangeInclusive<usize> {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (start, end, least, greatest) in [
        (a.x, b.x, rect.x, rect.right()),
        (a.y, b.y, rect.y, rect.bottom()),
    ] {
        let (start, along) = (f64::from(start), f64::from(end) - f64::from(start));
        // One that runs along this axis is beside the box or not all the way,
        // which was asked before.
        if along.abs() < 1.0 {
            continue;
        }
        // A pixel wider each way than the box, for what a sample is rounded.
        let one = (f64::from(least) - 1.0 - start) / along;
        let other = (f64::from(greatest) + 1.0 - start) / along;
        from = from.max(one.min(other));
        to = to.min(one.max(other));
    }
    let at = |t: f64| (t * steps as f64).max(0.0);
    (at(from).floor() as usize).saturating_sub(1)..=(at(to).ceil() as usize + 1).min(steps)
}

/// Whether any segment of one line properly crosses a segment of the other:
/// each passes from one side of the other to the other side. Lines that only
/// touch, or run along each other, do not cross.
fn lines_cross(a: &[Point], b: &[Point]) -> bool {
    a.windows(2)
        .any(|s| b.windows(2).any(|t| segments_cross(s[0], s[1], t[0], t[1])))
}

fn segments_cross(p1: Point, p2: Point, q1: Point, q2: Point) -> bool {
    // A cross product this small is taken as touching.
    const EPSILON: f32 = 1e-3;
    let orient =
        |a: Point, b: Point, c: Point| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    let (d1, d2) = (orient(q1, q2, p1), orient(q1, q2, p2));
    let (d3, d4) = (orient(p1, p2, q1), orient(p1, p2, q2));
    ((d1 > EPSILON && d2 < -EPSILON) || (d1 < -EPSILON && d2 > EPSILON))
        && ((d3 > EPSILON && d4 < -EPSILON) || (d3 < -EPSILON && d4 > EPSILON))
}

#[cfg(test)]
mod crossing {
    use super::{Point, Rect, crosses};

    /// Every sample of the line tried, as before the ones near were chosen.
    fn sampled(a: Point, b: Point, rect: &Rect) -> bool {
        let steps = (b.x - a.x).hypot(b.y - a.y).ceil().max(1.0) as usize;
        (0..=steps).any(|step| {
            let t = step as f32 / steps as f32;
            let (x, y) = (a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
            x > rect.x && x < rect.right() && y > rect.y && y < rect.bottom()
        })
    }

    #[test]
    fn a_line_crosses_a_box_as_when_every_sample_of_it_is_tried() {
        // A fixed sequence of numbers, the same in every run.
        let mut seed = 7_u64;
        let mut next = |most: f32| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 40) as f32 / 16_777_216.0 * most
        };
        let (mut inside, mut outside) = (0, 0);
        for turn in 0..20_000 {
            let size = [40.0, 900.0, 30_000.0][turn % 3];
            let a = Point {
                x: next(size),
                y: next(size),
            };
            let mut b = Point {
                x: next(size),
                y: next(size),
            };
            // Lines straight across and down, and nearly so.
            match turn % 7 {
                0 => b.x = a.x,
                1 => b.y = a.y,
                2 => b.x = a.x + 0.4,
                _ => {}
            }
            let rect = Rect {
                x: next(size),
                y: next(size),
                width: next(size / 9.0),
                height: next(30.0),
            };
            let crossed = crosses(&[a, b], &rect);
            assert_eq!(crossed, sampled(a, b, &rect), "{a:?} {b:?} {rect:?}");
            if crossed { inside += 1 } else { outside += 1 }
        }
        assert!(inside > 100 && outside > 100, "{inside} {outside}");
    }
}
