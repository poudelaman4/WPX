//! Deterministic ZIP writer for plugin packaging (Phase 6.7, D-43).
//!
//! "A zip for delivery is produced at package time, not during the build."
//! Entries are stored uncompressed, sorted by name, with a fixed DOS
//! timestamp (1980-01-01), so identical artifacts produce byte-identical
//! zips. Self-contained (no compression dependency): artifact trees are
//! PHP source, and the zip is a delivery container, not an archive store.

/// CRC-32 (IEEE 802.3, polynomial 0xEDB88320), bitwise.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    crc ^ 0xFFFF_FFFF
}

struct Central {
    name: Vec<u8>,
    crc: u32,
    size: u32,
    offset: u32,
}

// DOS date for 1980-01-01: ((1980-1980) << 9) | (1 << 5) | 1; time 00:00:00.
const DOS_DATE: u16 = 0x0021;
const DOS_TIME: u16 = 0x0000;
const VERSION: u16 = 20;
const FLAGS_UTF8: u16 = 0x0800;
const METHOD_STORED: u16 = 0;

/// Build a deterministic ZIP archive from `(name, contents)` entries.
/// Names use `/` separators and are sorted before writing.
pub fn build_zip(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut sorted: Vec<&(String, Vec<u8>)> = entries.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));

    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<Central> = Vec::new();
    for (name, contents) in &sorted {
        let name_bytes = name.as_bytes();
        let crc = crc32(contents);
        let size = contents.len() as u32;
        let offset = out.len() as u32;

        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes()); // local file header
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&FLAGS_UTF8.to_le_bytes());
        out.extend_from_slice(&METHOD_STORED.to_le_bytes());
        out.extend_from_slice(&DOS_TIME.to_le_bytes());
        out.extend_from_slice(&DOS_DATE.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes()); // compressed == stored
        out.extend_from_slice(&size.to_le_bytes()); // uncompressed
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra length
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(contents);

        central.push(Central { name: name_bytes.to_vec(), crc, size, offset });
    }

    let cd_start = out.len() as u32;
    for c in &central {
        out.extend_from_slice(&0x0201_4b50u32.to_le_bytes()); // central directory
        out.extend_from_slice(&VERSION.to_le_bytes()); // version made by
        out.extend_from_slice(&VERSION.to_le_bytes()); // version needed
        out.extend_from_slice(&FLAGS_UTF8.to_le_bytes());
        out.extend_from_slice(&METHOD_STORED.to_le_bytes());
        out.extend_from_slice(&DOS_TIME.to_le_bytes());
        out.extend_from_slice(&DOS_DATE.to_le_bytes());
        out.extend_from_slice(&c.crc.to_le_bytes());
        out.extend_from_slice(&c.size.to_le_bytes());
        out.extend_from_slice(&c.size.to_le_bytes());
        out.extend_from_slice(&(c.name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra length
        out.extend_from_slice(&0u16.to_le_bytes()); // comment length
        out.extend_from_slice(&0u16.to_le_bytes()); // disk number
        out.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        out.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        out.extend_from_slice(&c.offset.to_le_bytes());
        out.extend_from_slice(&c.name);
    }
    let cd_size = out.len() as u32 - cd_start;

    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes()); // end of central directory
    out.extend_from_slice(&0u16.to_le_bytes()); // disk
    out.extend_from_slice(&0u16.to_le_bytes()); // cd disk
    out.extend_from_slice(&(central.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_start.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // comment length
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_known_vectors() {
        assert_eq!(crc32(b""), 0x0000_0000);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b"The quick brown fox jumps over the lazy dog"), 0x414F_A339);
    }

    #[test]
    fn zip_is_deterministic_and_sorted() {
        let a = vec![
            ("demo/b.php".to_string(), b"b".to_vec()),
            ("demo/a.php".to_string(), b"a".to_vec()),
        ];
        let b = vec![
            ("demo/a.php".to_string(), b"a".to_vec()),
            ("demo/b.php".to_string(), b"b".to_vec()),
        ];
        let za = build_zip(&a);
        let zb = build_zip(&b);
        assert_eq!(za, zb, "entry order must not affect output");
        assert_eq!(&za[..4], b"PK\x03\x04");
        assert_eq!(&za[za.len() - 22..za.len() - 18], b"PK\x05\x06");
        let text = String::from_utf8_lossy(&za);
        let pa = text.find("demo/a.php").unwrap();
        let pb = text.find("demo/b.php").unwrap();
        assert!(pa < pb, "entries sorted by name");
    }

    #[test]
    fn zip_roundtrip_offsets() {
        let entries = vec![("x/one.txt".to_string(), b"hello".to_vec())];
        let z = build_zip(&entries);
        // Local header: name length at offset 26, contents right after name.
        let name_len = u16::from_le_bytes([z[26], z[27]]) as usize;
        assert_eq!(&z[30..30 + name_len], b"x/one.txt");
        assert_eq!(&z[30 + name_len..30 + name_len + 5], b"hello");
    }
}
