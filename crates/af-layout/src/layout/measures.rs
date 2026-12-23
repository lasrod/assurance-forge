//! The measures of what is drawn: sizes, gaps and margins, in the diagram's units.

/// The width of a Goal, Strategy, Context or neutral node.
pub(crate) const NODE_WIDTH: f32 = 240.0;

/// Between a shape's edge and its text.
pub(crate) const PADDING: f32 = 10.0;

/// How far a Strategy's top and bottom edges are moved sideways.
pub(crate) const SKEW: f32 = 16.0;

/// A Context's corner radius, at most half its height: a short Context has
/// GSN's round ends, and a tall one keeps its width for text.
pub(crate) const CONTEXT_RADIUS: f32 = 24.0;

/// The widest an Assumption's or Justification's text is wrapped.
pub(crate) const ELLIPSE_TEXT_WIDTH: f32 = 180.0;

/// The text widths tried for a Solution; the one that gives the smallest
/// circle wins.
pub(crate) const SOLUTION_TEXT_WIDTHS: [f32; 7] = [100.0, 120.0, 140.0, 160.0, 180.0, 200.0, 220.0];

/// The smallest height of any shape, and diameter of a circle.
pub(crate) const MIN_HEIGHT: f32 = 48.0;

/// The smallest width of an ellipse.
pub(crate) const MIN_ELLIPSE_WIDTH: f32 = 96.0;

/// Between the identifier, the name and the statement.
pub(crate) const GROUP_GAP: f32 = 4.0;

/// Above and below an away element's compartment's content.
pub(crate) const COMPARTMENT_PAD: f32 = 4.0;

/// An away assumption's or justification's arch: its height to its width,
/// as Table 1:4-1 draws it.
pub(crate) const ARCH_RATIO: f32 = 0.25;

/// Between a dome's letter and its arch.
pub(crate) const LETTER_GAP: f32 = 2.0;

/// An away solution's arch: a semi-circle (Table 1:4-1).
pub(crate) const SEMICIRCLE_RATIO: f32 = 0.5;

/// The miniature module symbol's body (GSN v3 Table 1:4-1), and its tab.
pub(crate) const SYMBOL_WIDTH: f32 = 14.0;

pub(crate) const SYMBOL_HEIGHT: f32 = 8.0;

pub(crate) const TAB_WIDTH: f32 = 6.0;

pub(crate) const TAB_HEIGHT: f32 = 3.0;

/// Between the module symbol and the module identifier.
pub(crate) const SYMBOL_GAP: f32 = 5.0;

/// A module or contract reference's tab (GSN v3 Table 1:4-1): a third of
/// the rectangle's width, short enough that a line arriving at the middle of
/// the top meets the rectangle, not the tab.
pub(crate) const REFERENCE_TAB_WIDTH: f32 = NODE_WIDTH / 3.0;

pub(crate) const REFERENCE_TAB_HEIGHT: f32 = 12.0;

/// The public decorator inside a rectangle: from its top and right sides.
pub(crate) const PUBLIC_INSET: f32 = 6.0;

/// The public decorator outside a curved outline: from the outline, and,
/// inside a rectangle, between it and the text below.
pub(crate) const PUBLIC_GAP: f32 = 2.0;

/// Across a compartment, what is not the module identifier.
pub(crate) const COMPARTMENT_INSET: f32 = 2.0 * PADDING + SYMBOL_WIDTH + SYMBOL_GAP;

/// The to-be-supported-by-contract symbol (Table 1:4-1): as wide as the
/// undeveloped diamond, its body and its two tabs a third of its width, in
/// the table's proportions.
pub(crate) const CONTRACT_HEIGHT: f32 = 18.0;

pub(crate) const CONTRACT_TAB_HEIGHT: f32 = 4.0;

/// Half the diagonal of the undeveloped diamond. A quarter of the space
/// between rows on each side of its centre: the mark says the argument stops
/// here unfinished, so it is read at the zoom a whole branch is seen at.
pub(crate) const DIAMOND: f32 = 16.0;

/// A choice's diamond (E14): wider than tall, as GSN v3 Figure 1:3-1
/// draws it.
pub(crate) const CHOICE_WIDTH: f32 = 36.0;

pub(crate) const CHOICE_HEIGHT: f32 = 20.0;

/// Between a choice's diamond and its label.
pub(crate) const CHOICE_LABEL_GAP: f32 = 6.0;

/// Between sibling subtrees.
pub(crate) const H_GAP: f32 = 40.0;

/// Between rows.
pub(crate) const V_GAP: f32 = 64.0;

/// Between shelves of trees.
pub(crate) const SHELF_GAP: f32 = 2.0 * V_GAP;

/// A shelf of trees is never narrower than this, so a case of a few trees
/// keeps them in one row.
pub(crate) const SHELF_WIDTH: f32 = 3000.0;

/// The width to height a case of many trees is packed towards: a screen's.
pub(crate) const SHELF_ASPECT: f32 = 1.6;

/// Between a node and the lane beside it.
pub(crate) const SIDE_GAP: f32 = 40.0;

/// The same, when a line that crosses it is challenged: room for the
/// challenge's arrow to reach that line.
pub(crate) const CHALLENGED_GAP: f32 = 72.0;

/// Between the nodes of one lane.
pub(crate) const STACK_GAP: f32 = 24.0;

/// Between a node and what challenges the line into it.
pub(crate) const NECK_GAP: f32 = 24.0;

/// How far from a node's corner a line to its lane leaves its side.
pub(crate) const LANE_PAD: f32 = 12.0;

/// The straight run a bent line ends with: the arrowhead and a little more.
pub(crate) const ARROW_RUN: f32 = ARROW_LENGTH + 2.0;

/// Half the width of the column under and over a node's middle that a routed
/// line keeps out of.
pub(crate) const COLUMN: f32 = 24.0;

/// The segments a curve is drawn as.
pub(crate) const CURVE_STEPS: usize = 12;

/// Around the whole diagram.
pub(crate) const MARGIN: f32 = 20.0;

pub(crate) const ARROW_LENGTH: f32 = 10.0;

pub(crate) const ARROW_HALF_WIDTH: f32 = 5.0;

/// How far an edge from a node to itself loops out to the right.
pub(crate) const LOOP: f32 = 24.0;
