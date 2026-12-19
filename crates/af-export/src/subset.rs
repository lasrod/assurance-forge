//! A subset of a TrueType face: the glyphs some texts draw, mapped from
//! their characters, with the ligatures and the kerning the layout shaped
//! them with, under a name of its own (DX3 of the diagram export plan).
//!
//! The subset keeps each glyph's outline and advance. It leaves out the
//! hinting (the TrueType instructions and the tables they need), the
//! vertical metrics and every layout table but what it writes itself: a
//! `GSUB` with the ligatures drawn and a `kern` table with the pairs drawn
//! side by side, which is what a browser applies when a face has no `GPOS`.
//! So a browser draws the texts with the subset as wide as the layout
//! measured them with the whole face.
//!
//! A subset is a modified version of the face under the SIL Open Font
//! License, and IBM Plex reserves the name "Plex": the subset is renamed,
//! and keeps the face's copyright and licence in its `name` table.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use af_layout::FaceUse;

/// Why a face could not be subset: it is not a TrueType face with the
/// tables a subset is made from, or a table is shorter than it says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unreadable;

type Read<T> = Result<T, Unreadable>;

fn u16_at(data: &[u8], at: usize) -> Read<u16> {
    data.get(at..at + 2)
        .map(|b| u16::from_be_bytes([b[0], b[1]]))
        .ok_or(Unreadable)
}

fn u32_at(data: &[u8], at: usize) -> Read<u32> {
    data.get(at..at + 4)
        .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
        .ok_or(Unreadable)
}

fn slice(data: &[u8], from: usize, to: usize) -> Read<&[u8]> {
    data.get(from..to).ok_or(Unreadable)
}

/// The tables of an sfnt, by tag.
fn tables(font: &[u8]) -> Read<HashMap<[u8; 4], &[u8]>> {
    let version = u32_at(font, 0)?;
    if version != 0x0001_0000 && version != u32::from_be_bytes(*b"true") {
        return Err(Unreadable);
    }
    let count = usize::from(u16_at(font, 4)?);
    let mut found = HashMap::new();
    for index in 0..count {
        let record = 12 + 16 * index;
        let tag: [u8; 4] = slice(font, record, record + 4)?
            .try_into()
            .map_err(|_| Unreadable)?;
        let offset = u32_at(font, record + 8)? as usize;
        let length = u32_at(font, record + 12)? as usize;
        found.insert(tag, slice(font, offset, offset + length)?);
    }
    Ok(found)
}

/// A face made of tables, written as TrueType or WOFF2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    /// By tag, in the order they are written.
    pub tables: Vec<([u8; 4], Vec<u8>)>,
}

/// The names a subset is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Naming<'a> {
    /// The family, such as `AF Export Sans`.
    pub family: &'a str,
    /// The style within it: `Regular` or `SemiBold`.
    pub style: &'a str,
}

/// The subset of `font` that draws what `used` says, named `naming`.
///
/// # Errors
///
/// [`Unreadable`] when `font` is not a TrueType face this reads.
pub fn subset(font: &[u8], used: &FaceUse, naming: Naming<'_>) -> Read<Face> {
    let tables = tables(font)?;
    let table = |tag: &[u8; 4]| tables.get(tag).copied().ok_or(Unreadable);
    let head = table(b"head")?;
    let hhea = table(b"hhea")?;
    let maxp = table(b"maxp")?;
    let hmtx = table(b"hmtx")?;
    let loca = table(b"loca")?;
    let glyf = table(b"glyf")?;
    let os2 = table(b"OS/2")?;
    let post = table(b"post")?;
    let name = table(b"name")?;

    let glyph_count = u16_at(maxp, 4)?;
    let long_loca = u16_at(head, 50)? == 1;
    let metrics_count = u16_at(hhea, 34)?;
    let glyph_data = |glyph: u16| -> Read<&[u8]> {
        if glyph >= glyph_count {
            return Err(Unreadable);
        }
        let i = usize::from(glyph);
        let (from, to) = if long_loca {
            (
                u32_at(loca, i * 4)? as usize,
                u32_at(loca, i * 4 + 4)? as usize,
            )
        } else {
            (
                usize::from(u16_at(loca, i * 2)?) * 2,
                usize::from(u16_at(loca, i * 2 + 2)?) * 2,
            )
        };
        if to < from {
            return Err(Unreadable);
        }
        slice(glyf, from, to)
    };

    // The glyphs kept, in the subset's order: the missing glyph first, then
    // the characters' in the order of the characters, so that characters
    // in a row get glyphs in a row; then the ligatures, and the parts of
    // composite glyphs.
    let mut order: Vec<u16> = Vec::new();
    let mut new_id: HashMap<u16, u16> = HashMap::new();
    let mut keep = |glyph: u16, order: &mut Vec<u16>| {
        if let std::collections::hash_map::Entry::Vacant(slot) = new_id.entry(glyph) {
            slot.insert(order.len() as u16);
            order.push(glyph);
        }
    };
    keep(0, &mut order);
    for glyph in used.glyphs.values() {
        keep(*glyph, &mut order);
    }
    for glyph in used.ligatures.values() {
        keep(*glyph, &mut order);
    }
    let mut at = 0;
    while at < order.len() {
        for part in components(glyph_data(order[at])?)? {
            keep(part, &mut order);
        }
        at += 1;
    }
    if order.len() > usize::from(u16::MAX) {
        return Err(Unreadable);
    }
    let count = order.len() as u16;
    let id = |glyph: u16| new_id.get(&glyph).copied();

    // glyf and loca.
    let mut glyf_out = Vec::new();
    let mut offsets = vec![0u32];
    for &glyph in &order {
        glyph_out(glyph_data(glyph)?, &id, &mut glyf_out)?;
        while glyf_out.len() % 4 != 0 {
            glyf_out.push(0);
        }
        offsets.push(glyf_out.len() as u32);
    }
    let short = glyf_out.len() < 0x2_0000;
    let mut loca_out = Vec::new();
    for offset in &offsets {
        if short {
            loca_out.extend_from_slice(&((offset / 2) as u16).to_be_bytes());
        } else {
            loca_out.extend_from_slice(&offset.to_be_bytes());
        }
    }

    // hmtx: every glyph its advance and left side bearing.
    let mut hmtx_out = Vec::new();
    for &glyph in &order {
        let (advance, lsb) = if glyph < metrics_count {
            let at = usize::from(glyph) * 4;
            (u16_at(hmtx, at)?, u16_at(hmtx, at + 2)?)
        } else {
            let last = usize::from(metrics_count.max(1) - 1) * 4;
            let at = usize::from(metrics_count) * 4 + usize::from(glyph - metrics_count) * 2;
            (u16_at(hmtx, last)?, u16_at(hmtx, at)?)
        };
        hmtx_out.extend_from_slice(&advance.to_be_bytes());
        hmtx_out.extend_from_slice(&lsb.to_be_bytes());
    }

    let mut head_out = slice(head, 0, 54)?.to_vec();
    head_out[8..12].copy_from_slice(&[0; 4]);
    head_out[50..52].copy_from_slice(&(if short { 0u16 } else { 1u16 }).to_be_bytes());

    let mut hhea_out = slice(hhea, 0, 36)?.to_vec();
    hhea_out[34..36].copy_from_slice(&count.to_be_bytes());

    let mut maxp_out = maxp.to_vec();
    put_u16(&mut maxp_out, 4, count)?;
    // No glyph has instructions now.
    if maxp_out.len() >= 32 {
        put_u16(&mut maxp_out, 26, 0)?;
    }

    let mut os2_out = os2.to_vec();
    let first = used.glyphs.keys().next().map_or(0, |c| *c as u32);
    let last = used.glyphs.keys().next_back().map_or(0, |c| *c as u32);
    put_u16(&mut os2_out, 64, first.min(0xFFFF) as u16)?;
    put_u16(&mut os2_out, 66, last.min(0xFFFF) as u16)?;

    // post version 3: no glyph names.
    let mut post_out = slice(post, 0, 32)?.to_vec();
    post_out[0..4].copy_from_slice(&0x0003_0000u32.to_be_bytes());

    let mapped: BTreeMap<u32, u16> = used
        .glyphs
        .iter()
        .filter_map(|(c, glyph)| Some((*c as u32, id(*glyph)?)))
        .collect();

    let mut out = vec![
        (*b"OS/2", os2_out),
        (*b"cmap", cmap(&mapped)),
        (*b"glyf", glyf_out),
        (*b"head", head_out),
        (*b"hhea", hhea_out),
        (*b"hmtx", hmtx_out),
        (*b"loca", loca_out),
        (*b"maxp", maxp_out),
        (*b"name", names(name, naming)?),
        (*b"post", post_out),
    ];
    let ligatures: BTreeMap<Vec<u16>, u16> = used
        .ligatures
        .iter()
        .filter_map(|(parts, glyph)| {
            Some((
                parts
                    .iter()
                    .map(|part| id(*part))
                    .collect::<Option<Vec<u16>>>()?,
                id(*glyph)?,
            ))
        })
        .filter(|(parts, _)| parts.len() > 1)
        .collect();
    if !ligatures.is_empty() {
        out.push((*b"GSUB", gsub(&ligatures)));
    }
    let pairs: BTreeMap<(u16, u16), i16> = used
        .kerning
        .iter()
        .filter(|(_, value)| **value != 0)
        .filter_map(|((a, b), value)| Some(((id(*a)?, id(*b)?), i16::try_from(*value).ok()?)))
        .collect();
    if !pairs.is_empty() {
        out.push((*b"kern", kern(&pairs)));
    }
    out.sort_by_key(|(tag, _)| *tag);
    let mut face = Face { tables: out };
    face.set_checksum_adjustment();
    Ok(face)
}

fn put_u16(data: &mut [u8], at: usize, value: u16) -> Read<()> {
    data.get_mut(at..at + 2)
        .ok_or(Unreadable)?
        .copy_from_slice(&value.to_be_bytes());
    Ok(())
}

const ARG_1_AND_2_ARE_WORDS: u16 = 0x0001;
const WE_HAVE_A_SCALE: u16 = 0x0008;
const MORE_COMPONENTS: u16 = 0x0020;
const WE_HAVE_AN_X_AND_Y_SCALE: u16 = 0x0040;
const WE_HAVE_A_TWO_BY_TWO: u16 = 0x0080;
const WE_HAVE_INSTRUCTIONS: u16 = 0x0100;

/// The size of a component's arguments and transform after its flags and
/// glyph.
fn component_size(flags: u16) -> usize {
    let arguments = if flags & ARG_1_AND_2_ARE_WORDS != 0 {
        4
    } else {
        2
    };
    let transform = if flags & WE_HAVE_A_SCALE != 0 {
        2
    } else if flags & WE_HAVE_AN_X_AND_Y_SCALE != 0 {
        4
    } else if flags & WE_HAVE_A_TWO_BY_TWO != 0 {
        8
    } else {
        0
    };
    arguments + transform
}

/// The glyphs a composite glyph is made of; none for a simple or empty one.
fn components(data: &[u8]) -> Read<Vec<u16>> {
    if data.is_empty() || (u16_at(data, 0)? as i16) >= 0 {
        return Ok(Vec::new());
    }
    let mut parts = Vec::new();
    let mut at = 10;
    loop {
        let flags = u16_at(data, at)?;
        parts.push(u16_at(data, at + 2)?);
        at += 4 + component_size(flags);
        if flags & MORE_COMPONENTS == 0 {
            return Ok(parts);
        }
    }
}

/// A glyph's data without its instructions, its components renumbered by
/// `id`, written to `out`.
fn glyph_out(data: &[u8], id: &impl Fn(u16) -> Option<u16>, out: &mut Vec<u8>) -> Read<()> {
    if data.is_empty() {
        return Ok(());
    }
    let contours = u16_at(data, 0)? as i16;
    if contours >= 0 {
        // Simple: the header and the contours' ends, no instructions, then
        // the flags and coordinates, to their exact end.
        let contours = contours as usize;
        let ends = 10 + 2 * contours;
        let points = if contours == 0 {
            0
        } else {
            usize::from(u16_at(data, ends - 2)?) + 1
        };
        let instructions = usize::from(u16_at(data, ends)?);
        let flags_at = ends + 2 + instructions;
        let mut at = flags_at;
        let (mut seen, mut x_size, mut y_size) = (0, 0, 0);
        while seen < points {
            let flag = *data.get(at).ok_or(Unreadable)?;
            at += 1;
            let mut times = 1;
            if flag & 0x08 != 0 {
                times += usize::from(*data.get(at).ok_or(Unreadable)?);
                at += 1;
            }
            seen += times;
            x_size += times
                * if flag & 0x02 != 0 {
                    1
                } else if flag & 0x10 != 0 {
                    0
                } else {
                    2
                };
            y_size += times
                * if flag & 0x04 != 0 {
                    1
                } else if flag & 0x20 != 0 {
                    0
                } else {
                    2
                };
        }
        let end = at + x_size + y_size;
        out.extend_from_slice(slice(data, 0, ends)?);
        out.extend_from_slice(&[0, 0]);
        out.extend_from_slice(slice(data, flags_at, end)?);
        return Ok(());
    }
    // Composite: each component renumbered, the instructions left out.
    out.extend_from_slice(slice(data, 0, 10)?);
    let mut at = 10;
    loop {
        let flags = u16_at(data, at)?;
        let glyph = id(u16_at(data, at + 2)?).ok_or(Unreadable)?;
        let size = component_size(flags);
        out.extend_from_slice(&(flags & !WE_HAVE_INSTRUCTIONS).to_be_bytes());
        out.extend_from_slice(&glyph.to_be_bytes());
        out.extend_from_slice(slice(data, at + 4, at + 4 + size)?);
        at += 4 + size;
        if flags & MORE_COMPONENTS == 0 {
            return Ok(());
        }
    }
}

/// The character map: format 4 for the Basic Multilingual Plane, and
/// format 12 for every character when one is beyond it or format 4 would
/// be too long.
fn cmap(mapped: &BTreeMap<u32, u16>) -> Vec<u8> {
    // Runs of characters in a row whose glyphs are in a row.
    let mut runs: Vec<(u32, u32, u16)> = Vec::new();
    for (&c, &glyph) in mapped {
        match runs.last_mut() {
            Some((start, end, first))
                if *end + 1 == c && u32::from(*first) + (c - *start) == u32::from(glyph) =>
            {
                *end = c;
            }
            _ => runs.push((c, c, glyph)),
        }
    }
    // The run's glyph for its start, so `glyph - start` is the same along it.
    let bmp: Vec<(u32, u32, u16)> = runs
        .iter()
        .copied()
        .filter(|(start, _, _)| *start < 0xFFFF)
        .map(|(start, end, glyph)| (start, end.min(0xFFFE), glyph))
        .collect();
    let beyond = runs.iter().any(|(_, end, _)| *end > 0xFFFE);
    let segments = bmp.len() + 1;
    let wide = beyond || segments > 8000;

    let mut format4 = Vec::new();
    let segments_written = if wide { 1 } else { segments };
    let power = largest_power_of_two(segments_written as u32);
    let search = 2 * power;
    format4.extend_from_slice(&4u16.to_be_bytes());
    format4.extend_from_slice(&((16 + 8 * segments_written) as u16).to_be_bytes());
    format4.extend_from_slice(&0u16.to_be_bytes());
    format4.extend_from_slice(&((2 * segments_written) as u16).to_be_bytes());
    format4.extend_from_slice(&(search as u16).to_be_bytes());
    format4.extend_from_slice(&(power.trailing_zeros() as u16).to_be_bytes());
    format4.extend_from_slice(&((2 * segments_written as u32 - search) as u16).to_be_bytes());
    let written: &[(u32, u32, u16)] = if wide { &[] } else { &bmp };
    for (_, end, _) in written {
        format4.extend_from_slice(&(*end as u16).to_be_bytes());
    }
    format4.extend_from_slice(&0xFFFFu16.to_be_bytes());
    format4.extend_from_slice(&0u16.to_be_bytes());
    for (start, _, _) in written {
        format4.extend_from_slice(&(*start as u16).to_be_bytes());
    }
    format4.extend_from_slice(&0xFFFFu16.to_be_bytes());
    for (start, _, glyph) in written {
        let delta = (u32::from(*glyph)).wrapping_sub(*start) as u16;
        format4.extend_from_slice(&delta.to_be_bytes());
    }
    format4.extend_from_slice(&1u16.to_be_bytes());
    for _ in 0..segments_written {
        format4.extend_from_slice(&0u16.to_be_bytes());
    }

    let mut format12 = Vec::new();
    if wide {
        format12.extend_from_slice(&12u16.to_be_bytes());
        format12.extend_from_slice(&0u16.to_be_bytes());
        format12.extend_from_slice(&((16 + 12 * runs.len()) as u32).to_be_bytes());
        format12.extend_from_slice(&0u32.to_be_bytes());
        format12.extend_from_slice(&(runs.len() as u32).to_be_bytes());
        for (start, end, glyph) in &runs {
            format12.extend_from_slice(&start.to_be_bytes());
            format12.extend_from_slice(&end.to_be_bytes());
            format12.extend_from_slice(&u32::from(*glyph).to_be_bytes());
        }
    }

    let records: u16 = if wide { 2 } else { 1 };
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&records.to_be_bytes());
    let first = 4 + 8 * u32::from(records);
    // Windows, Unicode BMP: format 4.
    out.extend_from_slice(&3u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&first.to_be_bytes());
    if wide {
        // Windows, Unicode full repertoire: format 12.
        out.extend_from_slice(&3u16.to_be_bytes());
        out.extend_from_slice(&10u16.to_be_bytes());
        out.extend_from_slice(&(first + format4.len() as u32).to_be_bytes());
    }
    out.extend_from_slice(&format4);
    out.extend_from_slice(&format12);
    out
}

fn largest_power_of_two(n: u32) -> u32 {
    if n == 0 {
        1
    } else {
        1 << (31 - n.leading_zeros())
    }
}

/// The name table: the face's copyright, version and licence, under the
/// subset's own names.
fn names(name: &[u8], naming: Naming<'_>) -> Read<Vec<u8>> {
    // The face's own English Windows names.
    let count = usize::from(u16_at(name, 2)?);
    let strings = usize::from(u16_at(name, 4)?);
    let mut own: BTreeMap<u16, String> = BTreeMap::new();
    for index in 0..count {
        let record = 6 + 12 * index;
        let (platform, encoding, language, id) = (
            u16_at(name, record)?,
            u16_at(name, record + 2)?,
            u16_at(name, record + 4)?,
            u16_at(name, record + 6)?,
        );
        if (platform, encoding, language) != (3, 1, 0x409) {
            continue;
        }
        let length = usize::from(u16_at(name, record + 8)?);
        let offset = strings + usize::from(u16_at(name, record + 10)?);
        let bytes = slice(name, offset, offset + length)?;
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
            .collect();
        own.insert(id, String::from_utf16_lossy(&units));
    }
    let family = naming.family;
    let style = naming.style;
    let full = format!("{family} {style}");
    let postscript: String = format!("{family}-{style}")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    let mut records: Vec<(u16, String)> = vec![
        (1, family.to_owned()),
        (2, style.to_owned()),
        (3, format!("{full}; subset")),
        (4, full.clone()),
        (6, postscript),
        (16, family.to_owned()),
        (17, style.to_owned()),
    ];
    for id in [0, 5, 13, 14] {
        if let Some(text) = own.get(&id) {
            records.push((id, text.clone()));
        }
    }
    records.sort_by_key(|(id, _)| *id);
    let mut data = Vec::new();
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&(records.len() as u16).to_be_bytes());
    out.extend_from_slice(&((6 + 12 * records.len()) as u16).to_be_bytes());
    for (id, text) in &records {
        let encoded: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
        out.extend_from_slice(&3u16.to_be_bytes());
        out.extend_from_slice(&1u16.to_be_bytes());
        out.extend_from_slice(&0x409u16.to_be_bytes());
        out.extend_from_slice(&id.to_be_bytes());
        out.extend_from_slice(&(encoded.len() as u16).to_be_bytes());
        out.extend_from_slice(&(data.len() as u16).to_be_bytes());
        data.extend_from_slice(&encoded);
    }
    out.extend_from_slice(&data);
    Ok(out)
}

/// The kerning of each pair, as the `kern` table's format 0: in subtables
/// of at most 10,000 pairs each, which the browsers apply together.
fn kern(pairs: &BTreeMap<(u16, u16), i16>) -> Vec<u8> {
    let all: Vec<(&(u16, u16), &i16)> = pairs.iter().collect();
    let chunks: Vec<&[(&(u16, u16), &i16)]> = all.chunks(10_000).collect();
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&(chunks.len() as u16).to_be_bytes());
    for chunk in chunks {
        let n = chunk.len() as u32;
        let power = largest_power_of_two(n);
        out.extend_from_slice(&0u16.to_be_bytes());
        out.extend_from_slice(&((14 + 6 * n) as u16).to_be_bytes());
        // Horizontal kerning, format 0.
        out.extend_from_slice(&0x0001u16.to_be_bytes());
        out.extend_from_slice(&(n as u16).to_be_bytes());
        out.extend_from_slice(&((6 * power) as u16).to_be_bytes());
        out.extend_from_slice(&(power.trailing_zeros() as u16).to_be_bytes());
        out.extend_from_slice(&((6 * (n - power)) as u16).to_be_bytes());
        for ((left, right), value) in chunk {
            out.extend_from_slice(&left.to_be_bytes());
            out.extend_from_slice(&right.to_be_bytes());
            out.extend_from_slice(&value.to_be_bytes());
        }
    }
    out
}

/// A `GSUB` with one feature, `liga`, for every script: one lookup that
/// puts each ligature in place of its parts, the longest first.
fn gsub(ligatures: &BTreeMap<Vec<u16>, u16>) -> Vec<u8> {
    // The ligatures by their first glyph, in the coverage's order.
    let mut sets: BTreeMap<u16, Vec<(&[u16], u16)>> = BTreeMap::new();
    for (parts, glyph) in ligatures {
        sets.entry(parts[0])
            .or_default()
            .push((&parts[1..], *glyph));
    }
    for set in sets.values_mut() {
        set.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.0.cmp(b.0)));
    }

    // The subtable: LigatureSubstFormat1, its coverage, its sets.
    let firsts: BTreeSet<u16> = sets.keys().copied().collect();
    let header = 6 + 2 * firsts.len();
    let mut set_tables = Vec::new();
    let mut set_offsets = Vec::new();
    for set in sets.values() {
        set_offsets.push(header + set_tables.len());
        let mut table = Vec::new();
        table.extend_from_slice(&(set.len() as u16).to_be_bytes());
        let mut body = Vec::new();
        let start = 2 + 2 * set.len();
        for (rest, glyph) in set {
            table.extend_from_slice(&((start + body.len()) as u16).to_be_bytes());
            body.extend_from_slice(&glyph.to_be_bytes());
            body.extend_from_slice(&((rest.len() + 1) as u16).to_be_bytes());
            for part in *rest {
                body.extend_from_slice(&part.to_be_bytes());
            }
        }
        table.extend_from_slice(&body);
        set_tables.extend_from_slice(&table);
    }
    let coverage_at = header + set_tables.len();
    let mut subtable = Vec::new();
    subtable.extend_from_slice(&1u16.to_be_bytes());
    subtable.extend_from_slice(&(coverage_at as u16).to_be_bytes());
    subtable.extend_from_slice(&(firsts.len() as u16).to_be_bytes());
    for offset in &set_offsets {
        subtable.extend_from_slice(&(*offset as u16).to_be_bytes());
    }
    subtable.extend_from_slice(&set_tables);
    subtable.extend_from_slice(&1u16.to_be_bytes());
    subtable.extend_from_slice(&(firsts.len() as u16).to_be_bytes());
    for first in &firsts {
        subtable.extend_from_slice(&first.to_be_bytes());
    }

    // Header (10), script list (DFLT, 20), feature list (liga, 14), lookup
    // list (4), lookup (8), then the subtable.
    let scripts = 10u16;
    let features = scripts + 20;
    let lookups = features + 14;
    let mut out = Vec::new();
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&scripts.to_be_bytes());
    out.extend_from_slice(&features.to_be_bytes());
    out.extend_from_slice(&lookups.to_be_bytes());
    // ScriptList: DFLT, its Script with a default LangSys and none else.
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(b"DFLT");
    out.extend_from_slice(&8u16.to_be_bytes());
    out.extend_from_slice(&4u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    // LangSys: no lookup order, no required feature, feature 0.
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&0xFFFFu16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    // FeatureList: liga, its Feature with lookup 0.
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(b"liga");
    out.extend_from_slice(&8u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    // LookupList: one lookup, ligature substitution, one subtable.
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&4u16.to_be_bytes());
    out.extend_from_slice(&4u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&8u16.to_be_bytes());
    out.extend_from_slice(&subtable);
    out
}

/// The checksum of a table, padded with zeros to four bytes.
fn checksum(data: &[u8]) -> u32 {
    data.chunks(4).fold(0u32, |sum, chunk| {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

impl Face {
    /// The face as a TrueType file: its tables in tag order, each at four
    /// bytes, with their checksums.
    pub fn to_ttf(&self) -> Vec<u8> {
        let count = self.tables.len() as u16;
        let power = largest_power_of_two(u32::from(count)) as u16;
        let mut out = Vec::new();
        out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
        out.extend_from_slice(&count.to_be_bytes());
        out.extend_from_slice(&(power * 16).to_be_bytes());
        out.extend_from_slice(&(power.trailing_zeros() as u16).to_be_bytes());
        out.extend_from_slice(&(count * 16 - power * 16).to_be_bytes());
        let mut offset = 12 + 16 * self.tables.len();
        for (tag, data) in &self.tables {
            out.extend_from_slice(tag);
            // `head`'s own checksum is taken with its adjustment as zero.
            let sum = if tag == b"head" && data.len() >= 12 {
                let mut zeroed = data.clone();
                zeroed[8..12].fill(0);
                checksum(&zeroed)
            } else {
                checksum(data)
            };
            out.extend_from_slice(&sum.to_be_bytes());
            out.extend_from_slice(&(offset as u32).to_be_bytes());
            out.extend_from_slice(&(data.len() as u32).to_be_bytes());
            offset += data.len().div_ceil(4) * 4;
        }
        for (_, data) in &self.tables {
            out.extend_from_slice(data);
            while out.len() % 4 != 0 {
                out.push(0);
            }
        }
        out
    }

    /// Sets `head`'s checksum adjustment, so the whole file sums to the
    /// number TrueType asks.
    fn set_checksum_adjustment(&mut self) {
        if let Some((_, head)) = self.tables.iter_mut().find(|(tag, _)| tag == b"head") {
            head[8..12].fill(0);
        }
        let sum = checksum(&self.to_ttf());
        if let Some((_, head)) = self.tables.iter_mut().find(|(tag, _)| tag == b"head") {
            head[8..12].copy_from_slice(&0xB1B0_AFBAu32.wrapping_sub(sum).to_be_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{Face, checksum, cmap, kern, largest_power_of_two};

    #[test]
    fn the_whole_file_sums_as_truetype_asks_and_head_s_own_sum_leaves_out_its_adjustment() {
        let mut head = vec![0u8; 54];
        head[0..4].copy_from_slice(&0x0001_0000u32.to_be_bytes());
        head[12..16].copy_from_slice(&0x5F0F_3CF5u32.to_be_bytes());
        // An adjustment left from the whole face is not counted.
        head[8..12].copy_from_slice(&0x1234_5678u32.to_be_bytes());
        let mut face = Face {
            tables: vec![(*b"OS/2", vec![7; 10]), (*b"head", head)],
        };
        face.set_checksum_adjustment();
        let ttf = face.to_ttf();
        assert_eq!(checksum(&ttf), 0xB1B0_AFBA);
        // The directory's entry for head: its tag, its checksum.
        let entry = 12 + 16;
        assert_eq!(&ttf[entry..entry + 4], b"head");
        let mut zeroed = face.tables[1].1.clone();
        zeroed[8..12].fill(0);
        assert_eq!(&ttf[entry + 4..entry + 8], &checksum(&zeroed).to_be_bytes());
    }

    #[test]
    fn a_character_map_joins_runs_of_characters_whose_glyphs_run_too() {
        let mapped: BTreeMap<u32, u16> = [(0x41, 1), (0x42, 2), (0x43, 3), (0x45, 7)].into();
        let table = cmap(&mapped);
        // One record, format 4, three segments: A–C, E, and the end.
        assert_eq!(&table[0..4], &[0, 0, 0, 1]);
        let format = &table[12..];
        assert_eq!(u16::from_be_bytes([format[0], format[1]]), 4);
        assert_eq!(u16::from_be_bytes([format[6], format[7]]), 6);
    }

    #[test]
    fn the_kerning_table_says_its_search_numbers() {
        assert_eq!(largest_power_of_two(5), 4);
        assert_eq!(largest_power_of_two(1), 1);
        let pairs: BTreeMap<(u16, u16), i16> = [((1, 2), -20), ((1, 3), 10), ((2, 1), 5)].into();
        let table = kern(&pairs);
        // nPairs 3, searchRange 12, entrySelector 1, rangeShift 6.
        assert_eq!(&table[10..18], &[0, 3, 0, 12, 0, 1, 0, 6]);
        assert_eq!(table.len(), 4 + 14 + 18);
    }
}
