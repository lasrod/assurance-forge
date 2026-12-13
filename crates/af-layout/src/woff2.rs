//! A WOFF2 file (W3C, WOFF File Format 2.0) read back into the TrueType
//! file its tables make (#1124). The web application fetches the Japanese
//! faces as WOFF2 and hands the core those bytes, which it measures with as
//! it measures a TrueType file: every table is the face's own, byte for byte.
//!
//! Only what the application's files are is read: tables with no transform,
//! `glyf` and `loca` included (transform 3), as `af-export`'s WOFF2 and the
//! interface's build (`ui/scripts/woff2.mjs`) write them. A transformed table
//! cannot be given back byte for byte without the face's own glyph
//! encoding, so it is refused, as a collection is.

use std::io::Read as _;

/// Why a file is not a WOFF2 face read here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Woff2Error {
    /// Not a WOFF2 file, or its header or directory does not read.
    Malformed,
    /// A font collection, which the measured faces never are.
    Collection,
    /// A table stored transformed.
    Transformed,
    /// Its tables are larger than [`TABLES_MAX`].
    TooLarge,
    /// Its Brotli stream does not give its tables.
    Compressed,
}

/// The most the tables of one face may hold together: the whole Plex Sans JP
/// is about 5.7 MB.
pub const TABLES_MAX: usize = 64 * 1024 * 1024;

/// Whether `bytes` start as a WOFF2 file does.
pub fn is_woff2(bytes: &[u8]) -> bool {
    bytes.starts_with(b"wOF2")
}

/// The tags a table's flags name by their index, in the format's order.
const KNOWN: [&[u8; 4]; 63] = [
    b"cmap", b"head", b"hhea", b"hmtx", b"maxp", b"name", b"OS/2", b"post", b"cvt ", b"fpgm",
    b"glyf", b"loca", b"prep", b"CFF ", b"VORG", b"EBDT", b"EBLC", b"gasp", b"hdmx", b"kern",
    b"LTSH", b"PCLT", b"VDMX", b"vhea", b"vmtx", b"BASE", b"GDEF", b"GPOS", b"GSUB", b"EBSC",
    b"JSTF", b"MATH", b"CBDT", b"CBLC", b"COLR", b"CPAL", b"SVG ", b"sbix", b"acnt", b"avar",
    b"bdat", b"bloc", b"bsln", b"cvar", b"fdsc", b"feat", b"fmtx", b"fvar", b"gvar", b"hsty",
    b"just", b"lcar", b"mort", b"morx", b"opbd", b"prop", b"trak", b"Zapf", b"Silf", b"Glat",
    b"Gloc", b"Feat", b"Sill",
];

/// Reads `bytes` front to back.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, count: usize) -> Result<&[u8], Woff2Error> {
        let end = self.at.checked_add(count).ok_or(Woff2Error::Malformed)?;
        let taken = self.bytes.get(self.at..end).ok_or(Woff2Error::Malformed)?;
        self.at = end;
        Ok(taken)
    }

    fn u8(&mut self) -> Result<u8, Woff2Error> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, Woff2Error> {
        let taken = self.take(2)?;
        Ok(u16::from_be_bytes([taken[0], taken[1]]))
    }

    fn u32(&mut self) -> Result<u32, Woff2Error> {
        let taken = self.take(4)?;
        Ok(u32::from_be_bytes([taken[0], taken[1], taken[2], taken[3]]))
    }

    /// A UIntBase128: seven bits a byte, the first the highest, at most
    /// five bytes, no leading zero byte, and no more than 32 bits.
    fn base128(&mut self) -> Result<u32, Woff2Error> {
        let mut value: u32 = 0;
        for index in 0..5 {
            let byte = self.u8()?;
            if index == 0 && byte == 0x80 {
                return Err(Woff2Error::Malformed);
            }
            if value & 0xFE00_0000 != 0 {
                return Err(Woff2Error::Malformed);
            }
            value = (value << 7) | u32::from(byte & 0x7F);
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(Woff2Error::Malformed)
    }
}

/// One table of the directory: its tag and its length.
struct Entry {
    tag: [u8; 4],
    length: usize,
}

/// The TrueType file of the WOFF2 file `bytes`: its tables, each as it was,
/// with a table directory, checksums and `head`'s checksum adjustment made
/// for them.
///
/// # Errors
///
/// A [`Woff2Error`] saying why the file is not read.
pub fn decode(bytes: &[u8]) -> Result<Vec<u8>, Woff2Error> {
    let mut reader = Reader { bytes, at: 0 };
    if reader.take(4)? != b"wOF2" {
        return Err(Woff2Error::Malformed);
    }
    let flavor = reader.u32()?;
    if flavor == u32::from_be_bytes(*b"ttcf") {
        return Err(Woff2Error::Collection);
    }
    let _length = reader.u32()?;
    let count = usize::from(reader.u16()?);
    let _reserved = reader.u16()?;
    let _sfnt_size = reader.u32()?;
    let compressed = reader.u32()? as usize;
    // The versions, and the metadata and private data, which a face does
    // not need.
    reader.take(24)?;
    if count == 0 {
        return Err(Woff2Error::Malformed);
    }
    let mut entries = Vec::with_capacity(count);
    let mut total: usize = 0;
    for _ in 0..count {
        let flags = reader.u8()?;
        let tag = match flags & 0x3F {
            0x3F => {
                let taken = reader.take(4)?;
                [taken[0], taken[1], taken[2], taken[3]]
            }
            known => **KNOWN.get(usize::from(known)).ok_or(Woff2Error::Malformed)?,
        };
        let length = reader.base128()? as usize;
        let version = flags >> 6;
        // glyf and loca have no transform at version 3; every other table
        // at version 0.
        let plain = if &tag == b"glyf" || &tag == b"loca" {
            version == 3
        } else {
            version == 0
        };
        if !plain {
            return Err(Woff2Error::Transformed);
        }
        total = total.checked_add(length).ok_or(Woff2Error::TooLarge)?;
        if total > TABLES_MAX {
            return Err(Woff2Error::TooLarge);
        }
        entries.push(Entry { tag, length });
    }
    let stream = reader.take(compressed)?;
    let mut tables = Vec::with_capacity(total);
    brotli_decompressor::Decompressor::new(stream, 4096)
        .take(total as u64 + 1)
        .read_to_end(&mut tables)
        .map_err(|_| Woff2Error::Compressed)?;
    if tables.len() != total {
        return Err(Woff2Error::Compressed);
    }
    Ok(sfnt(flavor, &entries, &tables))
}

/// The checksum of `data`: its big-endian 32-bit words added, the last
/// padded with zeros.
fn checksum(data: &[u8]) -> u32 {
    data.chunks(4).fold(0u32, |sum, chunk| {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

/// The TrueType file of `entries`, whose data lie one after another in
/// `tables`: the directory in tag order, each table at a multiple of four.
fn sfnt(flavor: u32, entries: &[Entry], tables: &[u8]) -> Vec<u8> {
    let count = entries.len();
    let mut data: Vec<([u8; 4], &[u8])> = Vec::with_capacity(count);
    let mut at = 0;
    for entry in entries {
        data.push((entry.tag, &tables[at..at + entry.length]));
        at += entry.length;
    }
    data.sort_by_key(|(tag, _)| *tag);
    let power = usize::BITS - 1 - count.leading_zeros();
    let search_range = 16usize << power;
    let header = 12 + 16 * count;
    let mut out = Vec::with_capacity(header + tables.len() + 4 * count);
    out.extend_from_slice(&flavor.to_be_bytes());
    out.extend_from_slice(&(count as u16).to_be_bytes());
    out.extend_from_slice(&(search_range as u16).to_be_bytes());
    out.extend_from_slice(&(power as u16).to_be_bytes());
    out.extend_from_slice(&((16 * count - search_range) as u16).to_be_bytes());
    let mut offset = header;
    let mut head = None;
    for (tag, table) in &data {
        let sum = if tag == b"head" && table.len() >= 12 {
            // Counted with its checksum adjustment as 0.
            let mut zeroed = table.to_vec();
            zeroed[8..12].fill(0);
            head = Some(offset);
            checksum(&zeroed)
        } else {
            checksum(table)
        };
        out.extend_from_slice(tag);
        out.extend_from_slice(&sum.to_be_bytes());
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(table.len() as u32).to_be_bytes());
        offset += table.len().div_ceil(4) * 4;
    }
    for (_, table) in &data {
        out.extend_from_slice(table);
        out.resize(out.len().div_ceil(4) * 4, 0);
    }
    if let Some(head) = head {
        out[head + 8..head + 12].fill(0);
        let adjustment = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
        out[head + 8..head + 12].copy_from_slice(&adjustment.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base128_reads_seven_bits_a_byte_and_refuses_what_the_format_does() {
        let read = |bytes: &[u8]| Reader { bytes, at: 0 }.base128();
        assert_eq!(read(&[63]), Ok(63));
        assert_eq!(read(&[0x81, 0x00]), Ok(128));
        assert_eq!(read(&[0xA4, 0x34]), Ok(0x1234));
        // A leading zero byte, more than 32 bits, more than five bytes.
        assert_eq!(read(&[0x80, 0x01]), Err(Woff2Error::Malformed));
        assert_eq!(
            read(&[0x9F, 0xFF, 0xFF, 0xFF, 0x7F]),
            Err(Woff2Error::Malformed)
        );
        assert_eq!(
            read(&[0x81, 0x80, 0x80, 0x80, 0x80, 0x00]),
            Err(Woff2Error::Malformed)
        );
    }

    #[test]
    fn what_is_not_woff2_is_refused() {
        assert_eq!(decode(b"OTTO"), Err(Woff2Error::Malformed));
        assert_eq!(decode(b""), Err(Woff2Error::Malformed));
        let mut collection = b"wOF2ttcf".to_vec();
        collection.resize(48, 0);
        assert_eq!(decode(&collection), Err(Woff2Error::Collection));
    }
}
