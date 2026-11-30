use dt::DtDocument;
use model::keymap::build;

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/../../fixtures/{}",
        env!("CARGO_MANIFEST_DIR"),
        name
    ))
    .unwrap()
}

#[test]
fn builds_model_from_real_keymap() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let m = build(&doc).unwrap();
    assert_eq!(m.layers.len(), 3);
    assert_eq!(m.layers[0].display_name, "CODE");
    assert_eq!(m.layers[0].bindings.len(), 60);
    assert_eq!(m.layers[0].bindings[0].text, "&kp ESC");
    let lower = &m.layers[1];
    assert!(lower
        .bindings
        .iter()
        .any(|b| b.behavior == "rgbfx" && b.params.contains(&"RGBFX_TOGGLE(0)".to_string())));
    assert!(m.hazards.len() >= 2);
    assert_eq!(m.file_sha256.len(), 64);
    let json = serde_json::to_string(&m).unwrap();
    assert!(json.contains("\"displayName\":\"CODE\""));
    assert!(json.contains("\"spanStart\""));
}
