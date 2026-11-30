use dt::DtDocument;
use model::keymap::{apply_edits, build, BindingEdit, EncoderEdit};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/../../fixtures/{}",
        env!("CARGO_MANIFEST_DIR"),
        name
    ))
    .unwrap()
}

#[test]
fn model_lists_all_six_encoders_with_factory_pairs() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let m = build(&doc).unwrap();
    assert_eq!(m.encoders.len(), 6);
    let l0 = m.encoders.iter().find(|e| e.label == "enc_l0").unwrap();
    assert_eq!(l0.cw, "&kp C_VOL_UP");
    assert_eq!(l0.ccw, "&kp C_VOL_DN");
    let r1 = m.encoders.iter().find(|e| e.label == "enc_r1").unwrap();
    assert_eq!(r1.cw, "&rgbfx RGBFX_HUE_UP(0)");
}

#[test]
fn batch_applies_keys_and_encoders_together() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let binds = vec![
        // Home-row mod on A (CODE layer index 25) and Space Cadet left shift (24).
        BindingEdit { layer_id: 0, index: 25, new_text: "&mt LCTRL A".into() },
        BindingEdit { layer_id: 0, index: 24, new_text: "&mt LSHFT LPAR".into() },
        // Caps Word on Raise at the G position (index 29).
        BindingEdit { layer_id: 2, index: 29, new_text: "&caps_word".into() },
    ];
    let encs = vec![EncoderEdit {
        label: "enc_r0".into(),
        cw: "&kp LC(TAB)".into(),
        ccw: "&kp LC(LS(TAB))".into(),
    }];
    let out = apply_edits(&doc, &binds, &encs).unwrap();
    assert!(out.error_spans().is_empty());
    let m = build(&out).unwrap();
    assert_eq!(m.layers[0].bindings[25].text, "&mt LCTRL A");
    assert_eq!(m.layers[0].bindings[24].text, "&mt LSHFT LPAR");
    assert_eq!(m.layers[2].bindings[29].text, "&caps_word");
    let r0 = m.encoders.iter().find(|e| e.label == "enc_r0").unwrap();
    assert_eq!(r0.cw, "&kp LC(TAB)");
    assert_eq!(r0.ccw, "&kp LC(LS(TAB))");
    // Neighbors untouched.
    assert_eq!(m.layers[0].bindings[26].text, "&kp S");
    let l0 = m.encoders.iter().find(|e| e.label == "enc_l0").unwrap();
    assert_eq!(l0.cw, "&kp C_VOL_UP");
}

#[test]
fn unknown_encoder_label_errors() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let encs = vec![EncoderEdit { label: "enc_x9".into(), cw: "&kp A".into(), ccw: "&kp B".into() }];
    assert!(apply_edits(&doc, &[], &encs).is_err());
}
