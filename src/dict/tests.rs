use super::*;

const FORMATTED_PREFIX: [u8; 8] = [0x37, 0xA4, 0x30, 0xEC, 1, 2, 3, 4];

#[test]
fn input_without_the_magic_number_or_under_8_bytes_is_content() {
    for bytes in [
        &b""[..],
        b"a",
        &FORMATTED_PREFIX[..7],
        b"no magic number at all",
    ] {
        let dictionary = Dictionary::new(bytes).unwrap();
        assert_eq!(
            (dictionary.id(), dictionary.is_empty()),
            (0, bytes.is_empty())
        );
        assert!(dictionary.entropy().is_none());
        assert_eq!(&dictionary.padded()[..bytes.len()], bytes);
        assert_eq!(dictionary.padded().len(), bytes.len() + WILDCOPY_OVERLENGTH);
    }
}

#[test]
fn a_formatted_dictionary_needs_valid_tables_and_offsets() {
    // Magic, ID, then nothing or garbage where the Huffman table starts.
    assert_eq!(
        Dictionary::new(&FORMATTED_PREFIX).err(),
        Some(Error::DictionaryCorrupted)
    );
    let garbage = [&FORMATTED_PREFIX[..], &[0xFF; 40]].concat();
    assert_eq!(
        Dictionary::new(&garbage).err(),
        Some(Error::DictionaryCorrupted)
    );
    let weights_only = [&FORMATTED_PREFIX[..], &[0x80 + 1, 0x11]].concat();
    assert_eq!(
        Dictionary::new(&weights_only).err(),
        Some(Error::DictionaryCorrupted)
    );
}

// Minimal valid formatted dictionary: magic, ID, 2-symbol Huffman table, three 2-symbol
// FSE tables (OF, ML, LL, log 5 with counts 16 + 16), repeat offsets [1, 4, 8], and `content`.
fn minimal_formatted_dictionary(content: &[u8]) -> Vec<u8> {
    // Direct Huffman weights: 1 explicit weight (1) + 1 implied (1), table_log = 1.
    let huf = [0x81u8, 0x10];
    // FSE NCount for table_log = 5 (bits 0..4 = 0), symbol 0 count = 16 (5 bits: 10001),
    // symbol 1 count = 16 (5 bits: 11111, since small = 14 and 31 - 14 = 17):
    // bits: 0000 | 10001 | 11111 = 0x3F10 -> [0x10, 0x3F].
    let fse = [0x10u8, 0x3F];
    let offsets = [1u32, 4, 8].map(u32::to_le_bytes);
    let mut dict = Vec::new();
    dict.extend_from_slice(&FORMATTED_PREFIX);
    dict.extend_from_slice(&huf);
    for _ in 0..3 {
        dict.extend_from_slice(&fse);
    }
    for bytes in offsets {
        dict.extend_from_slice(&bytes);
    }
    dict.extend_from_slice(content);
    dict
}

#[test]
fn formatted_dictionary_excludes_header_from_history() {
    let content = b"0123456789abcdef";
    let raw = minimal_formatted_dictionary(content);
    let dictionary = Dictionary::new(&raw).unwrap();
    assert_eq!(dictionary.id(), u32::from_le_bytes([1, 2, 3, 4]));
    assert!(!dictionary.is_empty());
    assert!(dictionary.entropy().is_some());
    assert_eq!(&dictionary.padded()[..content.len()], content);
    assert_eq!(
        dictionary.padded().len(),
        content.len() + WILDCOPY_OVERLENGTH
    );
}
