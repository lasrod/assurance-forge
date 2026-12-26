//! Measuring and wrapping text with the fonts the canvas draws with.
//!
//! The diagram's text uses DATUM's measured faces in the interface's order:
//! Plex Sans, then Plex Sans JP (plan decision D6). An identifier is set in
//! Plex Mono, with the two sans faces after it for what it lacks (DATUM
//! decision 0027). Each character comes from the first face of its stack that
//! has it, as in the browser, and a line is shaped as runs of one face each,
//! so kerning applies within a run and never across a change of face.
//!
//! Browsers kern Japanese three ways (#1015): Chromium within a character
//! and the punctuation after it, WebKit within a run of one script, and
//! Firefox not at all. No measure matches all three, so the Japanese faces
//! are measured on the safe side: a pair that the face kerns apart counts and
//! one it kerns together does not. A browser then draws Japanese text no
//! wider than it is measured, and up to a few pixels narrower. Latin text is
//! kerned as every browser kerns it. The browser build's text-width check
//! (goal G7) holds both against these faces.

use crate::work::Stop;
use harfrust::{Buffer, Feature, GlyphId, ShapeOptions, ShaperFont, Tag};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use unicode_linebreak::{BreakOpportunity, linebreaks};

/// A font weight the diagram uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weight {
    Regular,
    SemiBold,
}

/// What a text is set in: a weight of the sans stack, or the monospace stack
/// an identifier uses. Monospace is only ever regular in DATUM.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Font {
    /// `'DATUM Measured Sans', 'DATUM Measured Sans JP'` at 400.
    Regular,
    /// The same stack at 600.
    SemiBold,
    /// `'DATUM Measured Mono', 'DATUM Measured Sans', 'DATUM Measured Sans JP'`
    /// at 400.
    Mono,
}

impl Font {
    /// The weight the text is drawn at.
    pub fn weight(self) -> Weight {
        match self {
            Font::Regular | Font::Mono => Weight::Regular,
            Font::SemiBold => Weight::SemiBold,
        }
    }

    /// The faces to take a character from, first to last, as indices into
    /// the shaper's faces.
    fn stack(self) -> &'static [usize] {
        match self {
            Font::Regular => &[SANS_REGULAR, JAPANESE_REGULAR],
            Font::SemiBold => &[SANS_SEMIBOLD, JAPANESE_SEMIBOLD],
            Font::Mono => &[MONO_REGULAR, SANS_REGULAR, JAPANESE_REGULAR],
        }
    }
}

const SANS_REGULAR: usize = 0;
const SANS_SEMIBOLD: usize = 1;
const JAPANESE_REGULAR: usize = 2;
const JAPANESE_SEMIBOLD: usize = 3;
const MONO_REGULAR: usize = 4;

/// One of the five faces: which could not be read, for [`FontError`], and
/// which a [`TextUse`] is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FaceName {
    SansRegular,
    SansSemiBold,
    JapaneseRegular,
    JapaneseSemiBold,
    MonoRegular,
}

impl FaceName {
    /// The five, in the order [`Fonts::new`] takes them.
    pub const ALL: [FaceName; 5] = [
        FaceName::SansRegular,
        FaceName::SansSemiBold,
        FaceName::JapaneseRegular,
        FaceName::JapaneseSemiBold,
        FaceName::MonoRegular,
    ];

    /// Whether it is one of the two Japanese faces, which the web
    /// application hands in only once a text needs them (#1124).
    pub fn is_japanese(self) -> bool {
        matches!(self, FaceName::JapaneseRegular | FaceName::JapaneseSemiBold)
    }

    /// Its index among the shaper's faces.
    fn index(self) -> usize {
        match self {
            FaceName::SansRegular => SANS_REGULAR,
            FaceName::SansSemiBold => SANS_SEMIBOLD,
            FaceName::JapaneseRegular => JAPANESE_REGULAR,
            FaceName::JapaneseSemiBold => JAPANESE_SEMIBOLD,
            FaceName::MonoRegular => MONO_REGULAR,
        }
    }

    /// The weight it draws at.
    pub fn weight(self) -> Weight {
        match self {
            FaceName::SansSemiBold | FaceName::JapaneseSemiBold => Weight::SemiBold,
            _ => Weight::Regular,
        }
    }
}

/// What one face draws of some texts, as the layout shaped them: what a
/// subset of the face must hold to draw them the same (DX3 of the diagram
/// export plan).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FaceUse {
    /// Each character the face draws, and its glyph in the face's
    /// character map.
    pub glyphs: BTreeMap<char, u16>,
    /// Glyphs drawn in place of several characters side by side (a
    /// ligature, such as `fi`): their glyphs in the character map, and the
    /// glyph drawn.
    pub ligatures: BTreeMap<Vec<u16>, u16>,
    /// What shaping added to a glyph's advance, in the face's units, when
    /// the second glyph follows it: the face's kerning of each pair drawn
    /// side by side, 0 included.
    pub kerning: BTreeMap<(u16, u16), i32>,
    /// Characters drawn with the face's missing glyph, since no face of
    /// their stack has them: a subset cannot map them, and a browser draws
    /// them with a face of its own.
    pub missing: BTreeSet<char>,
    /// Whether shaping did what a character map, ligatures and the kerning
    /// of pairs cannot say: a glyph put in place of one character, several
    /// glyphs for one, a glyph moved off its place, or one pair kerned two
    /// ways. A subset made from this use may then draw some text a little
    /// differently.
    pub complex: bool,
}

impl FaceUse {
    /// Whether the face draws nothing of the texts.
    pub fn is_empty(&self) -> bool {
        self.glyphs.is_empty() && self.ligatures.is_empty()
    }
}

/// What each face draws of some texts ([`crate::Engine::text_use`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextUse {
    /// In the order of [`FaceName::ALL`].
    faces: [FaceUse; 5],
}

impl TextUse {
    pub fn face(&self, face: FaceName) -> &FaceUse {
        &self.faces[face.index()]
    }
}

/// A font file that is not a face the shaper can read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontError {
    pub face: FaceName,
}

/// The five faces, as bytes the shell hands in: whole TrueType or OpenType
/// files, or WOFF2 files of them (#1124), read back into the TrueType file
/// they hold (`woff2`). Each is read once, here; a clone shares the bytes
/// and what the shaper has read of them.
///
/// The two Japanese faces may be handed in later ([`Fonts::japanese_later`],
/// [`Fonts::add_japanese`]): the web application fetches them only once a
/// text needs them. Until then a text with a character the Latin faces of
/// its stack lack, and the Japanese faces have ([`Coverage`]), is not
/// measured with any face in place of them: the measure is marked wanting
/// (`Engine::wants_faces`) and the shell hands the faces in first.
#[derive(Clone)]
pub struct Fonts {
    /// In the order of the `*_REGULAR` and `*_SEMIBOLD` indices. A face not
    /// handed in holds the Latin face of its weight in its place, which is
    /// never shaped with (`present`).
    faces: [harfrust::Font; 5],
    /// The files the faces are read from, in the same order, as TrueType;
    /// empty for a face not handed in.
    bytes: [Arc<Vec<u8>>; 5],
    /// Whether each face has been handed in.
    present: [bool; 5],
    /// The characters the Japanese faces not handed in have, as the shell
    /// says; `None`: any character may be theirs.
    coverage: Option<Arc<Coverage>>,
}

/// The characters some faces have a glyph for, as the shaper finds them
/// (#1124): what the web application knows of the Japanese faces before it
/// fetches them, made by the build from the same files with
/// [`Coverage::of`]. A character outside it is measured without them as
/// with them, so it never wants them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Coverage {
    /// Inclusive ranges of code points, in order, apart and not touching.
    ranges: Vec<(u32, u32)>,
}

impl Coverage {
    /// The characters any of `faces` has a glyph for, as [`Fonts`] reads
    /// and the shaper maps them.
    ///
    /// # Errors
    ///
    /// A [`FontError`] naming the first that cannot be read, as `face`.
    pub fn of(faces: &[(FaceName, Vec<u8>)]) -> Result<Self, FontError> {
        let read = faces
            .iter()
            .map(|(face, bytes)| read_as(*face, bytes.clone()).map(|(_, font)| font))
            .collect::<Result<Vec<_>, _>>()?;
        let shapers: Vec<_> = read.iter().map(ShaperFont::new).collect();
        let mut ranges: Vec<(u32, u32)> = Vec::new();
        for c in (0..=0x10FFFF_u32).filter_map(char::from_u32) {
            let code = u32::from(c);
            if !shapers
                .iter()
                .any(|font| font.nominal_glyph(code).is_some())
            {
                continue;
            }
            match ranges.last_mut() {
                Some((_, end)) if *end + 1 == code => *end = code,
                _ => ranges.push((code, code)),
            }
        }
        Ok(Self { ranges })
    }

    /// The ranges as the page hands them over: each range's first and last
    /// code point, in turn.
    pub fn to_flat(&self) -> Vec<u32> {
        self.ranges
            .iter()
            .flat_map(|&(first, last)| [first, last])
            .collect()
    }

    /// The coverage `flat` says ([`Coverage::to_flat`]); `None` when it is
    /// not pairs of ranges in order, apart.
    pub fn from_flat(flat: &[u32]) -> Option<Self> {
        if !flat.len().is_multiple_of(2) {
            return None;
        }
        let ranges: Vec<(u32, u32)> = flat
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| (pair[0], pair[1]))
            .collect();
        let ordered = ranges
            .iter()
            .all(|(first, last)| first <= last && *last <= 0x10FFFF)
            && ranges
                .windows(2)
                .all(|pair| pair[0].1.saturating_add(1) < pair[1].0);
        ordered.then_some(Self { ranges })
    }

    /// Whether `c` is covered.
    pub fn contains(&self, c: char) -> bool {
        let code = u32::from(c);
        let at = self.ranges.partition_point(|&(_, last)| last < code);
        self.ranges.get(at).is_some_and(|&(first, _)| first <= code)
    }

    /// How many characters it holds.
    pub fn len(&self) -> usize {
        self.ranges
            .iter()
            .map(|(first, last)| (u64::from(*last) - u64::from(*first) + 1) as usize)
            .sum()
    }

    /// Whether it holds no character.
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }
}

impl std::fmt::Debug for Fonts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sizes = self.bytes.each_ref().map(|bytes| bytes.len());
        f.debug_struct("Fonts").field("bytes", &sizes).finish()
    }
}

/// `bytes` as a TrueType or OpenType file: a WOFF2 file read back into the
/// one it holds, any other as it is.
fn whole(bytes: Vec<u8>) -> Option<Vec<u8>> {
    if crate::woff2::is_woff2(&bytes) {
        crate::woff2::decode(&bytes).ok()
    } else {
        Some(bytes)
    }
}

/// `bytes` read as a face the shaper can use: a font file with the tables
/// text is measured with, `head`, `hhea` and `maxp`, and units per em from
/// 16 to 16384, as the shaper before `harfrust` required (#687). `read-fonts`
/// would measure a face with other units per em as if it had 1000.
fn read_face(bytes: &Arc<Vec<u8>>) -> Option<harfrust::Font> {
    let blob: Arc<dyn AsRef<[u8]> + Send + Sync> = bytes.clone();
    let font = harfrust::Font::new(harfrust::font::Blob::from(blob), 0)?;
    let metrics = font.metrics();
    let readable = (16..=16384).contains(&metrics.raw_units_per_em)
        && metrics.hhea_line.is_some()
        && metrics.num_glyphs > 0;
    readable.then_some(font)
}

/// `bytes` read as `face`: its TrueType file and what the shaper reads of it.
fn read_as(face: FaceName, bytes: Vec<u8>) -> Result<(Arc<Vec<u8>>, harfrust::Font), FontError> {
    let bytes = Arc::new(whole(bytes).ok_or(FontError { face })?);
    let font = read_face(&bytes).ok_or(FontError { face })?;
    Ok((bytes, font))
}

impl Fonts {
    /// DATUM's measured faces: Plex Sans, Plex Sans JP and Plex Mono, all
    /// five, as the desktop has them.
    ///
    /// # Errors
    ///
    /// A [`FontError`] naming the first file the shaper cannot read; an
    /// empty file is not one.
    pub fn new(
        sans_regular: Vec<u8>,
        sans_semibold: Vec<u8>,
        japanese_regular: Vec<u8>,
        japanese_semibold: Vec<u8>,
        mono_regular: Vec<u8>,
    ) -> Result<Self, FontError> {
        Self::read(
            sans_regular,
            sans_semibold,
            Some((japanese_regular, japanese_semibold)),
            mono_regular,
            None,
        )
    }

    /// The Latin and mono faces, the two Japanese ones to be handed in
    /// later ([`Fonts::add_japanese`]), as the web application starts
    /// (#1124). `coverage` says the characters the Japanese faces have;
    /// without it any character the Latin faces lack wants them.
    ///
    /// # Errors
    ///
    /// A [`FontError`] naming the first file the shaper cannot read.
    pub fn japanese_later(
        sans_regular: Vec<u8>,
        sans_semibold: Vec<u8>,
        mono_regular: Vec<u8>,
        coverage: Option<Coverage>,
    ) -> Result<Self, FontError> {
        Self::read(sans_regular, sans_semibold, None, mono_regular, coverage)
    }

    fn read(
        sans_regular: Vec<u8>,
        sans_semibold: Vec<u8>,
        japanese: Option<(Vec<u8>, Vec<u8>)>,
        mono_regular: Vec<u8>,
        coverage: Option<Coverage>,
    ) -> Result<Self, FontError> {
        let (sans_regular_bytes, sans_regular) = read_as(FaceName::SansRegular, sans_regular)?;
        let (sans_semibold_bytes, sans_semibold) = read_as(FaceName::SansSemiBold, sans_semibold)?;
        // In the order of the files, so the first that cannot be read is named.
        let japanese = japanese
            .map(|(regular, semibold)| {
                Ok((
                    read_as(FaceName::JapaneseRegular, regular)?,
                    read_as(FaceName::JapaneseSemiBold, semibold)?,
                ))
            })
            .transpose()?;
        let (mono_bytes, mono) = read_as(FaceName::MonoRegular, mono_regular)?;
        let empty = Arc::new(Vec::new());
        let mut fonts = Self {
            faces: [
                sans_regular.clone(),
                sans_semibold.clone(),
                sans_regular,
                sans_semibold,
                mono,
            ],
            bytes: [
                sans_regular_bytes,
                sans_semibold_bytes,
                empty.clone(),
                empty,
                mono_bytes,
            ],
            present: [true, true, false, false, true],
            coverage: coverage.map(Arc::new),
        };
        if let Some((regular, semibold)) = japanese {
            fonts.set_japanese(regular, semibold);
        }
        Ok(fonts)
    }

    /// Adds the two Japanese faces, which the web application fetches only
    /// once a text needs them (#1124). Nothing measured before changes: a
    /// text was measured only with faces handed in, and the Japanese faces
    /// come after the Latin ones in every stack.
    ///
    /// # Errors
    ///
    /// A [`FontError`] naming the first file the shaper cannot read; the
    /// faces are then as they were.
    pub fn add_japanese(&mut self, regular: Vec<u8>, semibold: Vec<u8>) -> Result<(), FontError> {
        let regular = read_as(FaceName::JapaneseRegular, regular)?;
        let semibold = read_as(FaceName::JapaneseSemiBold, semibold)?;
        self.set_japanese(regular, semibold);
        Ok(())
    }

    /// The two Japanese faces, read.
    fn set_japanese(
        &mut self,
        (regular_bytes, regular): (Arc<Vec<u8>>, harfrust::Font),
        (semibold_bytes, semibold): (Arc<Vec<u8>>, harfrust::Font),
    ) {
        self.faces[JAPANESE_REGULAR] = regular;
        self.faces[JAPANESE_SEMIBOLD] = semibold;
        self.bytes[JAPANESE_REGULAR] = regular_bytes;
        self.bytes[JAPANESE_SEMIBOLD] = semibold_bytes;
        self.present[JAPANESE_REGULAR] = true;
        self.present[JAPANESE_SEMIBOLD] = true;
    }

    /// Whether `face` has been handed in.
    pub fn has(&self, face: FaceName) -> bool {
        self.present[face.index()]
    }

    /// The file of `face`, as TrueType: as it was handed in, or the file a
    /// WOFF2 file held. Empty for a face not handed in.
    pub fn bytes(&self, face: FaceName) -> &[u8] {
        &self.bytes[face.index()]
    }
}

/// One wrapped line and its width in CSS pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub width: f32,
}

/// The faces made ready for one layout's shaping.
pub(crate) struct Shaper<'a> {
    /// In the order of the `*_REGULAR` and `*_SEMIBOLD` indices.
    faces: [ShaperFont<'a, 'static>; 5],
    /// Whether each face has been handed in.
    present: [bool; 5],
    /// Set when a character needed a face not handed in (#1124).
    wanting: &'a Cell<bool>,
    /// What the faces not handed in have ([`Fonts`]'s `coverage`).
    coverage: Option<&'a Coverage>,
    /// Asked as it measures whether the layout is to be given up.
    stop: Option<&'a Stop<'a>>,
}

impl<'a> Shaper<'a> {
    /// The faces of `fonts`; a character that needs a face not handed in
    /// sets `wanting`.
    pub(crate) fn new(fonts: &'a Fonts, wanting: &'a Cell<bool>) -> Self {
        Self {
            faces: fonts.faces.each_ref().map(ShaperFont::new),
            present: fonts.present,
            wanting,
            coverage: fonts.coverage.as_deref(),
            stop: None,
        }
    }

    /// The same, for a layout `stop` can end.
    pub(crate) fn until(self, stop: &'a Stop<'a>) -> Self {
        Self {
            stop: Some(stop),
            ..self
        }
    }

    /// What can end the layout this measures for.
    pub(crate) fn stop(&self) -> Option<&'a Stop<'a>> {
        self.stop
    }

    /// Whether the layout is given up: what is measured from then on is not
    /// used, so it is not shaped.
    pub(crate) fn stopped(&self) -> bool {
        self.stop.is_some_and(Stop::stopped)
    }

    /// The Latin face's ascent and descent, in units of the size, which set
    /// a line's baseline: the typographic line where the face asks for it,
    /// else `hhea`'s. Plex Mono's are the same (DATUM decision 0027), so an
    /// identifier and a name share a baseline.
    pub(crate) fn ascent_descent(&self) -> (f32, f32) {
        let face = &self.faces[SANS_REGULAR];
        let units = f32::from(face.units_per_em()).max(1.0);
        // `Fonts::new` checked that the face has `hhea`, so it has a line.
        let line = face.metrics().h_line();
        debug_assert!(line.is_some(), "a face without a line");
        line.map_or((0.0, 0.0), |line| {
            (
                line.ascender.to_f64() as f32 / units,
                line.descender.to_f64().abs() as f32 / units,
            )
        })
    }

    /// The glyph `face` maps `c` to, if it has one.
    fn glyph(&self, face: usize, c: char) -> Option<u16> {
        self.faces[face]
            .nominal_glyph(u32::from(c))
            .map(|glyph| glyph.to_u32() as u16)
    }

    /// The first face of `font`'s stack that has a glyph for `c`, else the
    /// stack's first face, whose missing glyph is then drawn. A face not
    /// handed in, reached before one that has it, may have it: unless its
    /// coverage says it has not, the measure is marked wanting (#1124), and
    /// the stack's first face stands in for a measure that is not to be
    /// used. One known not to have it is passed over, as when it is in.
    fn face_for(&self, c: char, font: Font) -> usize {
        let stack = font.stack();
        for &face in stack {
            if !self.present[face] {
                if self.coverage.is_some_and(|coverage| !coverage.contains(c)) {
                    continue;
                }
                self.wanting.set(true);
                return stack[0];
            }
            if self.glyph(face, c).is_some() {
                return face;
            }
        }
        stack[0]
    }

    /// Whether a character has needed a face not handed in since `wanting`
    /// was last cleared: what is measured from then on is not used, so it
    /// is not shaped (#1124).
    pub(crate) fn wants_faces(&self) -> bool {
        self.wanting.get()
    }

    /// The width of `text` on one line, in CSS pixels at `size`; 0 once a
    /// face is wanted ([`Shaper::wants_faces`]) or the layout given up.
    pub(crate) fn width(&self, text: &str, size: f32, font: Font) -> f32 {
        // A character shaped takes about as long as 16 steps of routing.
        if self.wants_faces()
            || self
                .stop
                .is_some_and(|stop| stop.after(64 + 16 * text.len()))
        {
            return 0.0;
        }
        let mut total = 0.0;
        self.each_run(text, font, |run, key| {
            total += self.run_width(run, key, size)
        });
        total
    }

    /// `text` as runs of one face each, as it is measured, each given to
    /// `each` with its face.
    fn each_run<'t>(&self, text: &'t str, font: Font, mut each: impl FnMut(&'t str, usize)) {
        let mut start = 0;
        let mut current: Option<usize> = None;
        for (index, c) in text.char_indices() {
            let key = self.face_for(c, font);
            match current {
                Some(run) if run == key => {}
                Some(run) => {
                    each(&text[start..index], run);
                    start = index;
                    current = Some(key);
                }
                None => current = Some(key),
            }
        }
        if let Some(run) = current {
            each(&text[start..], run);
        }
    }

    /// `run` shaped in its face, in the face's units. In a Japanese face each
    /// glyph's advance is the larger of its advance kerned and not, so only
    /// kerning that sets glyphs apart counts (#1015). That is the pair's own
    /// kerning because Plex Sans JP kerns a pair only through its first
    /// glyph's advance (each `kern` lookup's second value format is empty):
    /// a face that also moved the second glyph would need each pair taken
    /// apart.
    fn shape(&self, run: &str, face: usize) -> Buffer {
        let mut buffer = self.shape_with(run, face, true);
        if face == JAPANESE_REGULAR || face == JAPANESE_SEMIBOLD {
            // A run with no glyph kerned tighter than its own advance is
            // measured as shaped, and not shaped again.
            let font = &self.faces[face];
            let tighter = buffer
                .glyph_infos()
                .iter()
                .zip(buffer.glyph_positions())
                .any(|(info, position)| {
                    position.x_advance < font.glyph_h_advance(GlyphId::new(info.glyph_id))
                });
            if !tighter {
                return buffer;
            }
            let plain = self.shape_with(run, face, false);
            // Kerning moves glyphs and changes none, so the two line up; were
            // they not to, the run is measured unkerned.
            if plain.glyph_infos().len() != buffer.glyph_infos().len() {
                return plain;
            }
            for (kerned, plain) in buffer
                .glyph_positions_mut()
                .iter_mut()
                .zip(plain.glyph_positions())
            {
                kerned.x_advance = kerned.x_advance.max(plain.x_advance);
            }
        }
        buffer
    }

    /// `run` shaped in `face`, with the face's kerning or without it.
    fn shape_with(&self, run: &str, face: usize, kerned: bool) -> Buffer {
        let mut buffer = Buffer::new();
        buffer.push_str(run);
        buffer.guess_segment_properties();
        let no_kern = [Feature::new(Tag::new(b"kern"), 0, ..)];
        let features: &[Feature] = if kerned { &[] } else { &no_kern };
        let options = ShapeOptions::new().features(features);
        // Shaping refuses only a buffer shaped already or without a
        // direction, and this one is neither. Were it refused, a test fails
        // here; a release build measures the run as nothing.
        let shaped = harfrust::shape(&self.faces[face], &mut buffer, options);
        debug_assert!(shaped.is_ok(), "shaping refused: {shaped:?}");
        if shaped.is_err() {
            buffer.clear();
        }
        buffer
    }

    fn run_width(&self, run: &str, face: usize, size: f32) -> f32 {
        let shaped = self.shape(run, face);
        let advance: i64 = shaped
            .glyph_positions()
            .iter()
            .map(|position| i64::from(position.x_advance))
            .sum();
        let units = f32::from(self.faces[face].units_per_em()).max(1.0);
        advance as f32 * size / units
    }

    /// Adds what drawing `text` in `font` takes of each face to `using`:
    /// each run shaped as [`Shaper::width`] shapes it.
    pub(crate) fn text_use(&self, text: &str, font: Font, using: &mut TextUse) {
        let mut runs = Vec::new();
        self.each_run(text, font, |run, key| runs.push((run, key)));
        for (run, key) in runs {
            let face = &self.faces[key];
            let used = &mut using.faces[key];
            let shaped = self.shape(run, key);
            let infos = shaped.glyph_infos();
            let positions = shaped.glyph_positions();
            // The run's characters by their byte offset, which a glyph's
            // cluster names.
            let chars: Vec<(usize, char)> = run.char_indices().collect();
            let mapped = |c: char| self.glyph(key, c);
            for &(_, c) in &chars {
                match mapped(c) {
                    Some(glyph) => {
                        used.glyphs.insert(c, glyph);
                    }
                    None => {
                        used.missing.insert(c);
                    }
                }
            }
            // Each cluster: the glyphs that share it, and the characters
            // from its offset to the next cluster's.
            let mut at = 0;
            while at < infos.len() {
                let cluster = infos[at].cluster as usize;
                let mut end = at + 1;
                while end < infos.len() && infos[end].cluster as usize == cluster {
                    end += 1;
                }
                let next = infos
                    .get(end)
                    .map_or(run.len(), |info| info.cluster as usize);
                let characters: Vec<char> = chars
                    .iter()
                    .filter(|(offset, _)| *offset >= cluster && *offset < next)
                    .map(|(_, c)| *c)
                    .collect();
                let glyphs: Vec<u16> = infos[at..end]
                    .iter()
                    .map(|info| info.glyph_id as u16)
                    .collect();
                let wanted: Option<Vec<u16>> = characters.iter().map(|c| mapped(*c)).collect();
                match wanted {
                    // A character no face has: drawn as nothing a subset
                    // can say.
                    None => {}
                    Some(wanted) if wanted == glyphs => {}
                    Some(wanted) if glyphs.len() == 1 && wanted.len() > 1 => {
                        if *used.ligatures.entry(wanted).or_insert(glyphs[0]) != glyphs[0] {
                            used.complex = true;
                        }
                    }
                    _ => used.complex = true,
                }
                at = end;
            }
            // The kerning: what each glyph's advance has beyond its own.
            for (index, (info, position)) in infos.iter().zip(positions).enumerate() {
                if position.x_offset != 0 || position.y_offset != 0 || position.y_advance != 0 {
                    used.complex = true;
                }
                let glyph = info.glyph_id as u16;
                let own = face.glyph_h_advance(GlyphId::new(u32::from(glyph)));
                let added = position.x_advance - own;
                match infos.get(index + 1) {
                    Some(next) => {
                        let pair = (glyph, next.glyph_id as u16);
                        if *used.kerning.entry(pair).or_insert(added) != added {
                            used.complex = true;
                        }
                    }
                    // The last glyph of a run has nothing after it to kern.
                    None if added != 0 => used.complex = true,
                    None => {}
                }
            }
        }
    }

    /// `text` wrapped to `max_width`, by the Unicode line breaking algorithm.
    /// A word wider than the line is broken between characters. Spaces at the
    /// end of a line are not part of it. A mandatory break (a newline) ends a
    /// line; an empty line between two is kept, and one at the start or end
    /// is not. Spaces at the start of a line are not part of it either.
    pub(crate) fn wrap(&self, text: &str, size: f32, font: Font, max_width: f32) -> Vec<Line> {
        if self.wants_faces() || self.stopped() {
            return Vec::new();
        }
        let mut lines = Vec::new();
        let mut line = String::new();
        // The widths of the segments in `line`, to decide without shaping the
        // whole line at every break opportunity.
        let mut estimate = 0.0;
        let mut start = 0;
        for (end, opportunity) in linebreaks(text) {
            if self.stopped() {
                return lines;
            }
            let segment = &text[start..end];
            start = end;
            let mandatory = opportunity == BreakOpportunity::Mandatory;
            let segment = segment.trim_end_matches(['\n', '\r', '\u{2028}', '\u{2029}', '\u{85}']);
            let full = self.width(segment, size, font);
            let trimmed = if segment.ends_with(char::is_whitespace) {
                self.width(segment.trim_end(), size, font)
            } else {
                full
            };

            // Ends lines until the segment fits after what is left: an overflow
            // in `finish` carries a segment, which may leave no room either.
            while !line.trim_end().is_empty() && estimate + trimmed > max_width {
                self.finish(&mut lines, &mut line, size, font, max_width);
                estimate = self.width(&line, size, font);
            }
            // A line does not start with spaces: an indented statement is
            // laid out as its words.
            if line.trim_end().is_empty() {
                line.clear();
                estimate = 0.0;
            }
            let starts = line.is_empty() && segment.starts_with(char::is_whitespace);
            let segment = if starts {
                segment.trim_start()
            } else {
                segment
            };
            // Measured again only when the spaces at its start were removed.
            let (full, trimmed) = if starts {
                let full = self.width(segment, size, font);
                let trimmed = if segment.ends_with(char::is_whitespace) {
                    self.width(segment.trim_end(), size, font)
                } else {
                    full
                };
                (full, trimmed)
            } else {
                (full, trimmed)
            };
            if line.is_empty() && trimmed > max_width {
                // A word wider than the line.
                let (broken, rest) = self.break_word(segment, size, font, max_width);
                lines.extend(broken);
                line.push_str(rest);
                estimate = self.width(rest, size, font);
            } else {
                line.push_str(segment);
                estimate += full;
            }
            if mandatory {
                if line.trim_end().is_empty() {
                    // An empty line: kept between lines, not at the start or end.
                    if end < text.len() && !lines.is_empty() {
                        lines.push(Line {
                            text: String::new(),
                            width: 0.0,
                        });
                    }
                } else {
                    while !line.trim_end().is_empty() {
                        self.finish(&mut lines, &mut line, size, font, max_width);
                    }
                }
                line.clear();
                estimate = 0.0;
            }
        }
        // Blank lines before nothing but spaces or newlines are at the end.
        while lines.last().is_some_and(|line| line.text.is_empty()) {
            lines.pop();
        }
        lines
    }

    /// Ends `line`, measured whole. Kerning across a break opportunity can
    /// make it wider than the segments' sum; then the line ends at the last
    /// break whose head fits (at the first break if none does), and what
    /// follows, its spaces kept, is left in `line` to start the next line.
    fn finish(
        &self,
        lines: &mut Vec<Line>,
        line: &mut String,
        size: f32,
        font: Font,
        max_width: f32,
    ) {
        let text = line.trim_end().to_owned();
        let width = self.width(&text, size, font);
        if width > max_width {
            let breaks = break_points(&text);
            let chosen = breaks
                .iter()
                .rev()
                .map(|&split| (split, self.width(text[..split].trim_end(), size, font)))
                .find(|&(_, head)| head <= max_width)
                .or_else(|| {
                    breaks
                        .first()
                        .map(|&split| (split, self.width(text[..split].trim_end(), size, font)))
                });
            if let Some((split, head_width)) = chosen {
                lines.push(Line {
                    text: text[..split].trim_end().to_owned(),
                    width: head_width,
                });
                // `line` starts with `text`, so the split is a boundary in both.
                *line = line[split..].to_owned();
                return;
            }
        }
        lines.push(Line { text, width });
        line.clear();
    }

    /// Breaks a word wider than the line between characters. Returns the full
    /// lines and what is left for the next.
    fn break_word<'s>(
        &self,
        word: &'s str,
        size: f32,
        font: Font,
        max_width: f32,
    ) -> (Vec<Line>, &'s str) {
        let mut lines = Vec::new();
        let mut rest = word;
        let end = word.trim_end().len();
        // How many characters are looked at first: about a line of them. All
        // of a long word for each of its lines would be the square of it.
        let mut look = 64;
        while !self.stopped() {
            let inked = &rest[..end.saturating_sub(word.len() - rest.len())];
            // The longest prefix that fits, at least one character, by binary
            // search over the character boundaries: a prefix's width grows
            // with its length.
            let ends: Vec<usize> = inked
                .char_indices()
                .take(look)
                .map(|(index, c)| index + c.len_utf8())
                .collect();
            let Some(&seen) = ends.last() else {
                break;
            };
            if self.width(&inked[..seen], size, font) <= max_width {
                if seen == inked.len() {
                    break;
                }
                look *= 2;
                continue;
            }
            let (mut low, mut high) = (0, ends.len() - 1);
            while low < high {
                let middle = (low + high).div_ceil(2);
                if self.width(&rest[..ends[middle]], size, font) <= max_width {
                    low = middle;
                } else {
                    high = middle - 1;
                }
            }
            let (head, tail) = rest.split_at(ends[low]);
            lines.push(Line {
                text: head.to_owned(),
                width: self.width(head, size, font),
            });
            rest = tail;
            // A line of characters without a width had it look far ahead.
            look = 64;
        }
        (lines, rest)
    }
}

/// The allowed breaks inside `text`, in order: not at its start or end.
fn break_points(text: &str) -> Vec<usize> {
    linebreaks(text)
        .map(|(index, _)| index)
        .filter(|index| *index > 0 && *index < text.len())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{FaceName, Font, FontError, Fonts, Shaper, TextUse};

    fn fonts() -> Fonts {
        let read = |name: &str| {
            let path = format!("{}/../../testdata/fonts/{name}", env!("CARGO_MANIFEST_DIR"));
            std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
        };
        match Fonts::new(
            read("IBMPlexSans-Regular.ttf"),
            read("IBMPlexSans-SemiBold.ttf"),
            read("AFTestSansJP-Regular.ttf"),
            read("AFTestSansJP-SemiBold.ttf"),
            read("IBMPlexMono-Regular.ttf"),
        ) {
            Ok(fonts) => fonts,
            Err(error) => panic!("setup: {error:?}"),
        }
    }

    #[test]
    fn a_file_that_is_not_a_face_with_its_metrics_is_refused_by_name() {
        let read = |name: &str| {
            let path = format!("{}/../../testdata/fonts/{name}", env!("CARGO_MANIFEST_DIR"));
            std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
        };
        let sans = read("IBMPlexSans-Regular.ttf");
        // The same face without `hhea`: its table record renamed.
        let mut no_hhea = sans.clone();
        let tables = usize::from(u16::from_be_bytes([no_hhea[4], no_hhea[5]]));
        let record = (0..tables)
            .map(|index| 12 + 16 * index)
            .find(|&at| &no_hhea[at..at + 4] == b"hhea")
            .unwrap_or_else(|| panic!("setup: no hhea"));
        no_hhea[record..record + 4].copy_from_slice(b"hhex");
        // The same face with 20000 units per em, which `head` allows no
        // face: `head`'s offset in its record, then the field at 18.
        let mut too_many_units = sans.clone();
        let head = (0..tables)
            .map(|index| 12 + 16 * index)
            .find(|&at| &too_many_units[at..at + 4] == b"head")
            .unwrap_or_else(|| panic!("setup: no head"));
        let offset = u32::from_be_bytes([
            too_many_units[head + 8],
            too_many_units[head + 9],
            too_many_units[head + 10],
            too_many_units[head + 11],
        ]) as usize;
        too_many_units[offset + 18..offset + 20].copy_from_slice(&20000u16.to_be_bytes());
        let fonts = |japanese_semibold: Vec<u8>, mono: Vec<u8>| {
            Fonts::new(
                sans.clone(),
                read("IBMPlexSans-SemiBold.ttf"),
                read("AFTestSansJP-Regular.ttf"),
                japanese_semibold,
                mono,
            )
        };
        let mono = read("IBMPlexMono-Regular.ttf");
        let japanese = read("AFTestSansJP-SemiBold.ttf");
        assert!(fonts(japanese.clone(), mono.clone()).is_ok());
        assert_eq!(
            fonts(b"not a font".to_vec(), mono).err(),
            Some(FontError {
                face: FaceName::JapaneseSemiBold
            })
        );
        assert_eq!(
            fonts(japanese.clone(), no_hhea).err(),
            Some(FontError {
                face: FaceName::MonoRegular
            })
        );
        assert_eq!(
            fonts(japanese, too_many_units).err(),
            Some(FontError {
                face: FaceName::MonoRegular
            })
        );
    }

    #[test]
    fn a_japanese_face_records_only_kerning_that_sets_glyphs_apart() {
        // An export's subset carries the kerning the layout measured with, so
        // a browser drawing the export kerns Japanese no tighter than the
        // layout (#1015): い then い by +15, す then 。 by nothing.
        let fonts = fonts();
        let wanting = std::cell::Cell::new(false);
        let shaper = Shaper::new(&fonts, &wanting);
        let mut using = TextUse::default();
        shaper.text_use("いい。す。", Font::Regular, &mut using);
        let face = using.face(FaceName::JapaneseRegular);
        let glyph = |c: char| face.glyphs[&c];
        assert_eq!(face.kerning[&(glyph('い'), glyph('い'))], 15);
        assert_eq!(face.kerning[&(glyph('す'), glyph('。'))], 0);
        assert!(
            face.kerning.values().all(|value| *value >= 0),
            "{:?}",
            face.kerning
        );
    }

    /// `break_word` as it was before (#1681): every search over all that is
    /// left of the word.
    fn broken_whole(
        shaper: &Shaper<'_>,
        word: &str,
        font: Font,
        max: f32,
    ) -> (Vec<String>, String) {
        let (mut lines, mut rest) = (Vec::new(), word);
        while shaper.width(rest.trim_end(), 14.0, font) > max {
            let ends: Vec<usize> = rest
                .char_indices()
                .map(|(index, c)| index + c.len_utf8())
                .collect();
            let (mut low, mut high) = (0, ends.len() - 1);
            while low < high {
                let middle = (low + high).div_ceil(2);
                if shaper.width(&rest[..ends[middle]], 14.0, font) <= max {
                    low = middle;
                } else {
                    high = middle - 1;
                }
            }
            let (head, tail) = rest.split_at(ends[low]);
            lines.push(head.to_owned());
            rest = tail;
            if rest.is_empty() {
                break;
            }
        }
        (lines, rest.to_owned())
    }

    #[test]
    fn a_long_word_is_broken_where_a_search_of_all_of_it_breaks_it() {
        let fonts = fonts();
        let wanting = std::cell::Cell::new(false);
        let shaper = Shaper::new(&fonts, &wanting);
        let words = [
            String::new(),
            "i".to_owned(),
            "brake".to_owned(),
            "AVAToWaVe".repeat(90),
            "iiiiiiiillll".repeat(70),
            "安全性".repeat(120),
            "e\u{301}W".repeat(100),
            format!("{}   ", "path/to/evidence_".repeat(40)),
            format!("{}{}", "\u{301}".repeat(400), "b".repeat(300)),
            format!("{}{}", "m".repeat(200), " ".repeat(300)),
        ];
        for word in &words {
            for max in [1.0, 40.0, 180.0, 900.0] {
                let (lines, rest) = shaper.break_word(word, 14.0, Font::Regular, max);
                let lines: Vec<String> = lines.into_iter().map(|line| line.text).collect();
                assert_eq!(
                    (lines, rest.to_owned()),
                    broken_whole(&shaper, word, Font::Regular, max),
                    "{word} in {max}"
                );
            }
        }
    }

    #[test]
    fn a_line_too_wide_ends_at_the_last_break_that_fits_and_keeps_the_space() {
        let fonts = fonts();
        let wanting = std::cell::Cell::new(false);
        let shaper = Shaper::new(&fonts, &wanting);
        let width = |text: &str| shaper.width(text, 14.0, Font::Regular);
        // Wide enough for "aaa bbb", not for "aaa bbb ccc".
        let max = width("aaa bbb") + 1.0;
        let mut lines = Vec::new();
        let mut line = String::from("aaa bbb ccc ");
        shaper.finish(&mut lines, &mut line, 14.0, Font::Regular, max);
        let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
        assert_eq!(texts, ["aaa bbb"]);
        // What is carried keeps its space, so the next segment cannot join it.
        assert_eq!(line, "ccc ");
        // Narrower than "aaa bbb": the earlier break.
        let mut lines = Vec::new();
        let mut line = String::from("aaa bbb ccc ");
        shaper.finish(
            &mut lines,
            &mut line,
            14.0,
            Font::Regular,
            width("aaa") + 1.0,
        );
        assert_eq!(lines[0].text, "aaa");
        assert_eq!(line, "bbb ccc ");
    }
}
