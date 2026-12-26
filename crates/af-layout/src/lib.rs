//! Text measurement, diagram layout and the render model.
//!
//! [`Engine::layout`] turns the GSN view of a document ([`af_gsn::view::View`])
//! into a [`Diagram`]: every node's shape and wrapped text, and every edge's
//! line and arrowhead, positioned. The canvas, hit testing and the SVG export
//! all draw this one geometry.
//!
//! It does no I/O and builds for `wasm32-unknown-unknown`. The shell hands in
//! the fonts as bytes ([`Fonts`]).
//!
//! The layout is a layered tree (plan decision D7): SupportedBy children in
//! the row below their parent, InContextOf attachments in a lane on either
//! side of it, a challenge beside what it challenges, siblings in document
//! order. A node supported from more than one parent hangs from one a row
//! above it, so it is below all of them. Separate trees stand side by side in
//! shelves, so a case of many is not one long strip. The line of a relationship the tree
//! placed bends only in the clear band between two rows or between a node and
//! its lane; every other line (a second parent's, the one that closes a
//! cycle, a context of two nodes) is routed around the nodes (`route`).
//! A Solution, Context, Assumption or Justification with nothing under it
//! that several nodes use is drawn under each of them (`copies`, #996),
//! unless the engine is asked to draw it once ([`SharedLeaves`]).
//! [`check()`] measures the result.

mod architecture;
pub mod check;
mod copies;
mod layout;
pub mod legend;
mod model;
mod route;
pub mod svg;
mod text;
pub mod woff2;
mod work;

use std::cell::Cell;
use std::collections::HashMap;

pub use check::{
    AcpLabelOverlap, AcpSquareOverlap, BallLabelCrossing, BallOverlap, ChoiceLabelOverlap,
    ConnectorMisplaced, ContractMisplaced, CrossMisplaced, OffDiagramOverlap, PublicOverlap,
    Report, TabMisplaced, check,
};
pub use copies::SharedLeaves;
pub use layout::{OutlineRow, outline, repeated};
pub use model::{
    AcpMark, Arrowhead, AwayMark, Cross, Decorator, Diagram, DiagramEdge, DiagramNode, Head,
    LineStyle, LinkMark, MultiplicityMark, OffDiagram, Placement, Point, Rect, Shape, ShapeKind,
    TermMark, TextLine, TextRole,
};
pub use text::{Coverage, FaceName, FaceUse, Font, FontError, Fonts, Line, TextUse, Weight};

/// Text sizes, in CSS pixels. They come from DATUM's type tokens and follow
/// the user's text size, so the shell passes them in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    /// `type.control`: a node's name and statement.
    pub text_size: f32,
    pub text_line_height: f32,
    /// `type.metadata`: the identifier, and the letter of an Assumption or
    /// Justification.
    pub identifier_size: f32,
    pub identifier_line_height: f32,
}

impl Default for Style {
    /// DATUM's sizes at the browser's default text size: 14/20 and 12/16.
    fn default() -> Self {
        Self {
            text_size: 14.0,
            text_line_height: 20.0,
            identifier_size: 12.0,
            identifier_line_height: 16.0,
        }
    }
}

/// Lays out diagrams, keeping each text's wrapped lines between layouts.
pub struct Engine {
    fonts: Fonts,
    style: Style,
    shared: SharedLeaves,
    cache: Cache,
    widths: Widths,
    /// Whether the last layout needed a face not handed in (#1124).
    wanting: Cell<bool>,
    /// Whether the last measure outside a layout did: its own, so a measure
    /// between a layout and its check does not hide the layout's want.
    measuring: Cell<bool>,
    /// How many layouts it has run ([`Engine::layouts`]).
    layouts: u64,
}

/// Wrapped lines by text, role and wrap width.
pub(crate) type Cache = HashMap<(String, TextRole, u32), Vec<Line>>;

/// The widths [`TermMarker`] measured, by text, size (its bits) and font:
/// kept as the wrapped texts are, until the cache is dropped, so they grow
/// with the texts an editing session makes, as `Cache` does.
type Widths = HashMap<(String, u32, Font), f32>;

impl Engine {
    pub fn new(fonts: Fonts, style: Style) -> Self {
        Self {
            fonts,
            style,
            shared: SharedLeaves::default(),
            cache: HashMap::new(),
            widths: HashMap::new(),
            wanting: Cell::new(false),
            measuring: Cell::new(false),
            layouts: 0,
        }
    }

    /// Whether the last layout or measure needed a face not handed in yet
    /// (#1124): a text held a character the Latin faces of its stack lack,
    /// and the Japanese faces were not there to say whether they have it.
    /// Its answer is not to be used: from that text on nothing is shaped
    /// or kept (what was measured before it is right, and kept), and once
    /// the faces are handed in ([`Engine::add_japanese`]) the same call
    /// measures the text as it always has.
    ///
    /// It says the last layout's want, and the last measure's since: a
    /// layout clears both, a measure outside one only its own.
    pub fn wants_faces(&self) -> bool {
        self.wanting.get() || self.measuring.get()
    }

    /// A layout's start: nothing wanted yet.
    fn unmark(&self) {
        self.wanting.set(false);
        self.measuring.set(false);
    }

    /// Adds the two Japanese faces ([`Fonts::add_japanese`]). What was
    /// measured before is kept: it was measured only with faces handed in,
    /// so it measures the same with these.
    ///
    /// # Errors
    ///
    /// A [`FontError`] naming the first file the shaper cannot read.
    pub fn add_japanese(&mut self, regular: Vec<u8>, semibold: Vec<u8>) -> Result<(), FontError> {
        self.fonts.add_japanese(regular, semibold)?;
        self.wanting.set(false);
        self.measuring.set(false);
        Ok(())
    }

    /// The shaper for one measure outside a layout: what it marks wanting
    /// starts unmarked, and is its own.
    fn shaper(&self) -> text::Shaper<'_> {
        self.measuring.set(false);
        text::Shaper::new(&self.fonts, &self.measuring)
    }

    /// How many layouts it has run, of any kind: what a test counts to
    /// see that a diagram known to want faces is not laid out again
    /// (#1124).
    pub fn layouts(&self) -> u64 {
        self.layouts
    }

    pub fn style(&self) -> Style {
        self.style
    }

    /// Changes the text sizes, which drops every kept measurement.
    /// Says whether anything changed. A size that is not a finite number
    /// greater than 0, such as a token that did not resolve, changes nothing.
    pub fn set_style(&mut self, style: Style) -> bool {
        if style == self.style || !Self::style_is_usable(style) {
            return false;
        }
        self.style = style;
        self.cache.clear();
        self.widths.clear();
        true
    }

    /// How a shared leaf is drawn (#996): once under each node that uses
    /// it, the default, or once.
    pub fn shared_leaves(&self) -> SharedLeaves {
        self.shared
    }

    /// Draws shared leaves as `shared` says from the next layout on. Says
    /// whether anything changed. The wrapped texts are kept: a copy's are
    /// its element's.
    pub fn set_shared_leaves(&mut self, shared: SharedLeaves) -> bool {
        let changed = shared != self.shared;
        self.shared = shared;
        changed
    }

    /// Whether every size in `style` is a finite number greater than 0.
    pub fn style_is_usable(style: Style) -> bool {
        [
            style.text_size,
            style.text_line_height,
            style.identifier_size,
            style.identifier_line_height,
        ]
        .iter()
        .all(|size| size.is_finite() && *size > 0.0)
    }

    /// `view` as a small picture of the argument (#1488): the diagram with
    /// the identifiers and marks alone, no name, statement or description,
    /// the identifiers large enough to read when it is drawn at about a
    /// third of its size. Laid out as [`Engine::layout`] lays the diagram
    /// out; the engine, its style and what it keeps are as they were.
    pub fn picture(&self, view: &af_gsn::view::View) -> Diagram {
        const STYLE: Style = Style {
            text_size: 14.0,
            text_line_height: 20.0,
            identifier_size: 32.0,
            identifier_line_height: 36.0,
        };
        let mut view = view.clone();
        view.descriptions.clear();
        for node in &mut view.nodes {
            node.name = None;
            node.statement = None;
        }
        let wanting = Cell::new(false);
        let shaper = text::Shaper::new(&self.fonts, &wanting);
        layout::layout(&view, &shaper, STYLE, &mut Cache::new(), &[], self.shared)
    }

    /// The diagram for `view`. The same view gives the same diagram.
    pub fn layout(&mut self, view: &af_gsn::view::View) -> Diagram {
        self.unmark();
        let shaper = text::Shaper::new(&self.fonts, &self.wanting);
        let laid = layout::layout(view, &shaper, self.style, &mut self.cache, &[], self.shared);
        self.layouts += 1;
        laid
    }

    /// [`Engine::layout`], asking `stop` as it goes whether to give up:
    /// `None` when told to, and nothing measured is kept, as the last text
    /// was measured in part.
    pub fn layout_until(
        &mut self,
        view: &af_gsn::view::View,
        stop: &dyn Fn() -> bool,
    ) -> Option<Diagram> {
        self.unmark();
        let stop = work::Stop::new(stop);
        let shaper = text::Shaper::new(&self.fonts, &self.wanting).until(&stop);
        let laid = layout::layout(view, &shaper, self.style, &mut self.cache, &[], self.shared);
        if stop.stopped() {
            self.cache.clear();
            return None;
        }
        self.layouts += 1;
        Some(laid)
    }

    /// The architecture view's diagram (contracts plan CA9 to CA11, CA13):
    /// its module and contract symbols in rows, a line for each link with
    /// the arrowheads of Table 1:4-4, and the interface connectors of
    /// Table 1:4-3. The same architecture gives the same diagram.
    pub fn layout_architecture(
        &mut self,
        architecture: &af_gsn::architecture::Architecture,
    ) -> Diagram {
        self.unmark();
        let shaper = text::Shaper::new(&self.fonts, &self.wanting);
        let laid = architecture::layout(architecture, &shaper, self.style, &mut self.cache);
        self.layouts += 1;
        laid
    }

    /// The diagram of a fragment of a split export (DX9 and DX10 of the
    /// diagram export plan): `view`, the fragment's nodes and lines, laid
    /// out as [`Engine::layout`] lays out any view, with GSN's off-diagram
    /// decorator on each node `off_diagram` names, and the room it takes
    /// kept clear of the rest. The canvas never asks for it.
    pub fn layout_split(
        &mut self,
        view: &af_gsn::view::View,
        off_diagram: &[OffDiagram],
    ) -> Diagram {
        self.unmark();
        let shaper = text::Shaper::new(&self.fonts, &self.wanting);
        let laid = layout::layout(
            view,
            &shaper,
            self.style,
            &mut self.cache,
            off_diagram,
            self.shared,
        );
        self.layouts += 1;
        laid
    }

    /// The legend of GSN's symbols (#1320): a small diagram for each
    /// [`legend::Symbol`], in [`legend::Symbol::ALL`]'s order, placed with
    /// the layout's own sizes and decorators at the engine's text sizes.
    /// Its labels are identifiers in the Latin faces, which are always
    /// handed in; they are wrapped apart from the diagram's texts, whose
    /// kept lines they do not join.
    pub fn legend(&self) -> Vec<legend::Piece> {
        let wanting = Cell::new(false);
        let shaper = text::Shaper::new(&self.fonts, &wanting);
        legend::pieces(&shaper, self.style, &mut HashMap::new())
    }

    /// Drops every kept measurement: the wrapped texts and the term marks'
    /// widths. The core calls it when a document is opened or closed, so
    /// the caches hold one document's text (and the texts of every language
    /// shown, and of every edit, until then).
    pub fn clear_cache(&mut self) {
        self.cache.clear();
        self.widths.clear();
    }

    /// How many wrapped texts are kept.
    pub fn cached_texts(&self) -> usize {
        self.cache.len()
    }

    /// The width of one line of `text`, in CSS pixels, as the diagram measures
    /// it.
    pub fn measure(&self, text: &str, size: f32, font: Font) -> f32 {
        self.shaper().width(text, size, font)
    }

    /// Where `node`'s statement, `statement`, uses terms: for each use, the
    /// bytes of `statement` and the term's id, in text order, one mark on
    /// each statement line the use is on (L5). The lines are the statement's
    /// own text, in order, with the spaces at breaks left out, so each is
    /// found in it after the one before. A statement that repeats the name
    /// is drawn as the name: its lines are the name's.
    pub fn term_marks(
        &self,
        node: &DiagramNode,
        statement: &str,
        uses: &[(std::ops::Range<usize>, impl AsRef<str>)],
    ) -> Vec<TermMark> {
        let shaper = self.shaper();
        term_marks(
            node,
            statement,
            uses,
            &mut MARKS_SIZE.clone(),
            |text, size, font| shaper.width(text, size, font),
        )
    }

    /// Where `node`'s drawn name, `name`, and statement, `statement`, hold
    /// web addresses (#1038): one mark on each line an address is on, found
    /// as [`Engine::term_marks`] finds a term's lines.
    pub fn link_marks(
        &self,
        node: &DiagramNode,
        name: Option<&str>,
        statement: Option<&str>,
    ) -> Vec<LinkMark> {
        let shaper = self.shaper();
        link_marks(
            node,
            name,
            statement,
            &mut MARKS_SIZE.clone(),
            |text, size, font| shaper.width(text, size, font),
        )
    }

    /// [`Engine::term_marks`] for the nodes of a diagram: one shaper for all
    /// of them, made only if a width is not kept, and the widths kept
    /// between diagrams until the cache is dropped. Making a shaper for each
    /// node, and measuring each node's marks again at every edit, was most
    /// of the time a diagram with a glossary took (H5 of
    /// `docs/roadmap/responsiveness.md`).
    pub fn term_marker(&mut self) -> TermMarker<'_> {
        self.measuring.set(false);
        TermMarker {
            fonts: &self.fonts,
            wanting: &self.measuring,
            shaper: None,
            widths: &mut self.widths,
            left: MARKS_SIZE,
        }
    }

    /// The faces the engine measures with.
    pub fn fonts(&self) -> &Fonts {
        &self.fonts
    }

    /// What each face draws of `diagram`'s text, shaped as it was measured:
    /// what the SVG export's subsets of the faces hold (DX3 of the diagram
    /// export plan).
    pub fn text_use(&self, diagram: &Diagram) -> TextUse {
        let shaper = self.shaper();
        let mut using = TextUse::default();
        let mut add = |line: &TextLine| shaper.text_use(&line.text, line.role.font(), &mut using);
        for node in &diagram.nodes {
            node.text.iter().for_each(&mut add);
            node.away
                .iter()
                .flat_map(|away| &away.label)
                .for_each(&mut add);
            // The name an off-diagram decorator gives (DX9), and an
            // interface connector's identifier (CA11).
            for decorator in &node.decorators {
                if let Decorator::OffDiagram { label, .. } | Decorator::Connector { label, .. } =
                    decorator
                {
                    add(label);
                }
            }
        }
        for edge in &diagram.edges {
            edge.acps.iter().map(|acp| &acp.label).for_each(&mut add);
            edge.multiplicity
                .iter()
                .filter_map(|ball| ball.label.as_ref())
                .for_each(&mut add);
        }
        for node in &diagram.nodes {
            for decorator in &node.decorators {
                if let Decorator::Letter { text, .. } = decorator {
                    shaper.text_use(&text.to_string(), Font::SemiBold, &mut using);
                }
            }
        }
        using
    }

    /// `text` wrapped to `max_width`, as the diagram wraps it.
    pub fn wrap(&self, text: &str, size: f32, font: Font, max_width: f32) -> Vec<Line> {
        self.shaper().wrap(text, size, font, max_width)
    }
}

/// How many bytes the marks of one diagram's terms may take, and those of its
/// addresses: each has the whole term's id or address, on every line it is on
/// and on every copy of a shared leaf, so a small file could ask for more
/// memory than there is. Past it the uses left have no underline and no link
/// on the diagram; their text is drawn.
const MARKS_SIZE: usize = 32 << 20;

/// How long the part of a line before a mark may be before measuring it counts
/// too, in bytes: longer than any line of characters that have a width.
const LINE_BEFORE: usize = 1024;

/// Whether a mark that holds `text` may still be made, of the `left` bytes,
/// after `before` of its line. All of that is measured and the measure kept, for
/// each mark: characters without a width make a line of any length.
fn mark_fits(left: &mut usize, text: &str, before: usize) -> bool {
    let size = std::mem::size_of::<LinkMark>()
        + text.len()
        + before.saturating_sub(LINE_BEFORE).saturating_mul(4);
    *left = left.checked_sub(size).unwrap_or_default();
    *left > 0
}

/// Marks terms on the nodes of one diagram ([`Engine::term_marker`]).
pub struct TermMarker<'e> {
    fonts: &'e Fonts,
    wanting: &'e Cell<bool>,
    shaper: Option<text::Shaper<'e>>,
    widths: &'e mut Widths,
    /// How many bytes of marks may still be made, of [`MARKS_SIZE`].
    left: usize,
}

impl TermMarker<'_> {
    /// What [`Engine::term_marks`] gives for `node`.
    pub fn term_marks(
        &mut self,
        node: &DiagramNode,
        statement: &str,
        uses: &[(std::ops::Range<usize>, impl AsRef<str>)],
    ) -> Vec<TermMark> {
        let Self {
            fonts,
            wanting,
            shaper,
            widths,
            left,
        } = self;
        term_marks(node, statement, uses, left, |text, size, font| {
            let key = (text.to_owned(), size.to_bits(), font);
            if let Some(width) = widths.get(&key) {
                return *width;
            }
            let width = shaper
                .get_or_insert_with(|| text::Shaper::new(fonts, wanting))
                .width(text, size, font);
            // Kept only if measured with the faces it needs (#1124).
            if !wanting.get() {
                widths.insert(key, width);
            }
            width
        })
    }
}

impl TermMarker<'_> {
    /// What [`Engine::link_marks`] gives for `node`, with the widths kept.
    pub fn link_marks(
        &mut self,
        node: &DiagramNode,
        name: Option<&str>,
        statement: Option<&str>,
    ) -> Vec<LinkMark> {
        let Self {
            fonts,
            wanting,
            shaper,
            widths,
            left,
        } = self;
        link_marks(node, name, statement, left, |text, size, font| {
            let key = (text.to_owned(), size.to_bits(), font);
            if let Some(width) = widths.get(&key) {
                return *width;
            }
            let width = shaper
                .get_or_insert_with(|| text::Shaper::new(fonts, wanting))
                .width(text, size, font);
            // Kept only if measured with the faces it needs (#1124).
            if !wanting.get() {
                widths.insert(key, width);
            }
            width
        })
    }
}

/// The lines of `node` in `role`, each with the bytes of `text` it draws:
/// each found in `text` after the one before, as the breaks leave out the
/// spaces at them. A line not found (a text cut short) ends the search.
fn lines_in<'n>(node: &'n DiagramNode, role: TextRole, text: &str) -> Vec<(usize, &'n TextLine)> {
    let mut placed = Vec::new();
    let mut cursor = 0;
    for line in node.text.iter().filter(|line| line.role == role) {
        let Some(at) = text
            .get(cursor..)
            .and_then(|rest| rest.find(line.text.as_str()))
        else {
            break;
        };
        placed.push((cursor + at, line));
        cursor += at + line.text.len();
    }
    placed
}

/// Where `node`'s name and statement hold web addresses
/// ([`Engine::link_marks`]), with `width` measuring a text at a size in a
/// font. A statement drawn as the name has no lines of its own, so no marks.
fn link_marks(
    node: &DiagramNode,
    name: Option<&str>,
    statement: Option<&str>,
    left: &mut usize,
    mut width: impl FnMut(&str, f32, Font) -> f32,
) -> Vec<LinkMark> {
    let mut marks = Vec::new();
    let mut occurrence: u32 = 0;
    for (role, text) in [(TextRole::Name, name), (TextRole::Statement, statement)] {
        let Some(text) = text else {
            continue;
        };
        if *left == 0 {
            return marks;
        }
        let found = af_weblink::candidates(text);
        if found.is_empty() {
            continue;
        }
        let font = role.font();
        let lines = lines_in(node, role, text);
        // Both are in text order: the lines before an address are before the
        // next one too.
        let mut before = 0;
        for range in found {
            while lines
                .get(before)
                .is_some_and(|(start, line)| start + line.text.len() <= range.start)
            {
                before += 1;
            }
            for (start, line) in &lines[before..] {
                if *start >= range.end {
                    break;
                }
                let end = start + line.text.len();
                let from = range.start.max(*start);
                let to = range.end.min(end);
                if from >= to {
                    continue;
                }
                if !mark_fits(left, &text[range.clone()], from - start) {
                    return marks;
                }
                marks.push(LinkMark {
                    address: text[range.clone()].to_owned(),
                    occurrence,
                    x: line.x + width(&line.text[..from - start], line.size, font),
                    baseline: line.baseline,
                    width: width(&line.text[from - start..to - start], line.size, font),
                    size: line.size,
                });
            }
            occurrence = occurrence.saturating_add(1);
        }
    }
    marks
}

/// Where `node`'s statement uses terms ([`Engine::term_marks`]), with
/// `width` measuring a text at a size in a font.
fn term_marks(
    node: &DiagramNode,
    statement: &str,
    uses: &[(std::ops::Range<usize>, impl AsRef<str>)],
    left: &mut usize,
    mut width: impl FnMut(&str, f32, Font) -> f32,
) -> Vec<TermMark> {
    let (role, font) = if node
        .text
        .iter()
        .any(|line| line.role == TextRole::Statement)
    {
        (TextRole::Statement, Font::Regular)
    } else {
        (TextRole::Name, Font::SemiBold)
    };
    let mut marks = Vec::new();
    if *left == 0 {
        return marks;
    }
    let mut cursor = 0;
    let mut past = 0;
    for line in node.text.iter().filter(|line| line.role == role) {
        let Some(at) = statement
            .get(cursor..)
            .and_then(|rest| rest.find(line.text.as_str()))
        else {
            break;
        };
        let start = cursor + at;
        let end = start + line.text.len();
        cursor = end;
        // Both are in text order: a use that ends before this line is before
        // the next one too.
        while uses.get(past).is_some_and(|(range, _)| range.end <= start) {
            past += 1;
        }
        for (occurrence, (range, term)) in uses.iter().enumerate().skip(past) {
            if range.start >= end {
                break;
            }
            let from = range.start.max(start);
            let to = range.end.min(end);
            if from >= to {
                continue;
            }
            if !mark_fits(left, term.as_ref(), from - start) {
                return marks;
            }
            let before = &line.text[..from - start];
            let used = &line.text[from - start..to - start];
            marks.push(TermMark {
                term: term.as_ref().to_owned(),
                occurrence: u32::try_from(occurrence).unwrap_or(u32::MAX),
                x: line.x + width(before, line.size, font),
                baseline: line.baseline,
                width: width(used, line.size, font),
                size: line.size,
            });
        }
    }
    marks
}
