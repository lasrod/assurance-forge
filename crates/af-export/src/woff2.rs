//! A face as WOFF2 (W3C, WOFF File Format 2.0): its tables, none
//! transformed, as one Brotli stream. A browser loads it from a `data:` URL
//! in the SVG's `@font-face` (DX3 of the diagram export plan).

use std::io::Write as _;

use crate::subset::Face;

/// `face` as a WOFF2 file.
pub fn encode(face: &Face) -> Vec<u8> {
    // In tag order, with `loca` straight after `glyf`, as the format asks
    // of the two.
    let mut tables: Vec<&([u8; 4], Vec<u8>)> = face
        .tables
        .iter()
        .filter(|(tag, _)| tag != b"loca")
        .collect();
    if let (Some(glyf), Some(loca)) = (
        tables.iter().position(|(tag, _)| tag == b"glyf"),
        face.tables.iter().find(|(tag, _)| tag == b"loca"),
    ) {
        tables.insert(glyf + 1, loca);
    }
    let mut directory = Vec::new();
    let mut stream = Vec::new();
    for (tag, data) in &tables {
        // An arbitrary tag follows; glyf and loca are not transformed (3),
        // nor is any other table (0).
        let transform = if tag == b"glyf" || tag == b"loca" {
            3
        } else {
            0
        };
        directory.push(0x3F | (transform << 6));
        directory.extend_from_slice(tag);
        base128(data.len() as u32, &mut directory);
        stream.extend_from_slice(data);
    }
    let compressed = brotli(&stream);
    let sfnt_size = 12
        + 16 * tables.len()
        + tables
            .iter()
            .map(|(_, data)| data.len().div_ceil(4) * 4)
            .sum::<usize>();
    let unpadded = 48 + directory.len() + compressed.len();
    let length = unpadded.div_ceil(4) * 4;

    let mut out = Vec::with_capacity(length);
    out.extend_from_slice(b"wOF2");
    out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    out.extend_from_slice(&(length as u32).to_be_bytes());
    out.extend_from_slice(&(tables.len() as u16).to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&(sfnt_size as u32).to_be_bytes());
    out.extend_from_slice(&(compressed.len() as u32).to_be_bytes());
    // Version 1.0; no metadata, no private data.
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&[0; 20]);
    out.extend_from_slice(&directory);
    out.extend_from_slice(&compressed);
    out.resize(length, 0);
    out
}

/// `value` as a UIntBase128: seven bits a byte, the first the highest, each
/// but the last with its top bit set, no leading zero byte.
fn base128(value: u32, out: &mut Vec<u8>) {
    let mut bytes = [0u8; 5];
    let mut n = 0;
    let mut rest = value;
    loop {
        bytes[n] = (rest & 0x7F) as u8;
        n += 1;
        rest >>= 7;
        if rest == 0 {
            break;
        }
    }
    for i in (0..n).rev() {
        out.push(bytes[i] | if i > 0 { 0x80 } else { 0 });
    }
}

/// `data` compressed with Brotli in its mode for fonts.
fn brotli(data: &[u8]) -> Vec<u8> {
    let mut compressed = Vec::new();
    {
        let mut writer = brotli::CompressorWriter::with_params(
            &mut compressed,
            4096,
            &brotli::enc::BrotliEncoderParams {
                quality: 11,
                lgwin: 22,
                mode: brotli::enc::backward_references::BrotliEncoderMode::BROTLI_MODE_FONT,
                size_hint: data.len(),
                ..Default::default()
            },
        );
        // Writing to a vector does not fail.
        let _ = writer.write_all(data);
    }
    compressed
}

#[cfg(test)]
mod tests {
    use super::base128;

    #[test]
    fn base128_is_big_endian_seven_bits_a_byte() {
        let mut out = Vec::new();
        base128(63, &mut out);
        base128(128, &mut out);
        base128(0x1234, &mut out);
        assert_eq!(out, [63, 0x81, 0x00, 0xA4, 0x34]);
    }
}
