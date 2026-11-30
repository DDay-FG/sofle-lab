use model::packing::*;

#[test]
fn rgbfx_roundtrip() {
    let v = pack_rgbfx(0xFF, 3, 7);
    assert_eq!(v, 0xFF03_0007);
    assert_eq!(unpack_rgbfx(v), (0xFF, 3, 7));
}

#[test]
fn enye_pair_packs_with_negative_offset() {
    let v = pack_unicode_pair(0x00F1, 0x00D1).unwrap();
    assert_eq!(unpack_unicode_pair(v), (0x00F1, 0x00D1));
}

#[test]
fn ascii_pair_packs_with_negative_offset() {
    let v = pack_unicode_pair('a' as u32, 'A' as u32).unwrap();
    assert_eq!(unpack_unicode_pair(v), ('a' as u32, 'A' as u32));
}

#[test]
fn eszett_pair_refuses() {
    assert!(pack_unicode_pair(0x00DF, 0x1E9E).is_none());
}

#[test]
fn oversized_lower_codepoint_refuses() {
    assert!(pack_unicode_pair(0x20_0000, 0x20_0001).is_none());
}

#[test]
fn step_blob_roundtrip_and_length_guard() {
    let steps = vec![
        MacroStep { step_type: 0, value: 0x0004 },
        MacroStep { step_type: 1, value: 0x1F600 },
    ];
    let blob = encode_steps(&steps);
    assert_eq!(blob.len(), 10);
    assert_eq!(decode_steps(&blob).unwrap(), steps);
    assert!(decode_steps(&blob[..7]).is_err());
}
