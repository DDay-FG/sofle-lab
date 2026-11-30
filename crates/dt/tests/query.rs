use dt::DtDocument;

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/../../fixtures/{}",
        env!("CARGO_MANIFEST_DIR"),
        name
    ))
    .unwrap()
}

#[test]
fn finds_three_layers_in_order() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let layers = doc.keymap_layers();
    assert_eq!(layers.len(), 3);
    assert_eq!(layers[0].name, "default_layer");
    assert_eq!(layers[0].display_name.as_deref(), Some("CODE"));
    assert_eq!(layers[1].display_name.as_deref(), Some("Lower"));
    assert_eq!(layers[2].display_name.as_deref(), Some("Raise"));
    for l in &layers {
        assert!(
            l.bindings_span.is_some() && l.sensor_bindings_span.is_some(),
            "layer {} misses spans",
            l.name
        );
    }
}

#[test]
fn bindings_span_excludes_angle_brackets() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let l = &doc.keymap_layers()[0];
    let span = l.bindings_span.clone().unwrap();
    let text = &doc.source()[span];
    assert!(!text.starts_with('<') && !text.ends_with('>'), "got: {text:.40}");
    assert!(text.trim_start().starts_with("&kp ESC"), "got: {:.40}", text.trim_start());
}

#[test]
fn finds_custom_behaviors() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let behaviors = doc.behavior_nodes();
    let names: Vec<_> = behaviors.iter().filter_map(|b| b.label.clone()).collect();
    for expect in ["oledanim", "dmac", "mwheel", "enc_l0", "enc_r2"] {
        assert!(names.iter().any(|n| n == expect), "missing {expect} in {names:?}");
    }
    let dmac = behaviors.iter().find(|b| b.label.as_deref() == Some("dmac")).unwrap();
    assert_eq!(dmac.compatible.as_deref(), Some("zmk,behavior-dynamic-macro"));
}

#[test]
fn encoder_bindings_have_two_cells_groups() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let spans = doc.labeled_node_cells_spans("enc_l0", "bindings");
    assert_eq!(spans.len(), 2);
    assert_eq!(doc.source()[spans[0].clone()].trim(), "&kp C_VOL_UP");
    assert_eq!(doc.source()[spans[1].clone()].trim(), "&kp C_VOL_DN");
    assert!(doc.labeled_node_cells_spans("no_such", "bindings").is_empty());
}

#[test]
fn hazard_spans_cover_spi_and_encoder_blocks() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let src = doc.source().to_string();
    let hz = doc.hazard_spans();
    assert!(hz.iter().any(|r| src[r.clone()].contains("SPIM_MOSI")), "no pinctrl hazard");
    assert!(hz.iter().any(|r| src[r.clone()].contains("steps = <60>")), "no encoder hazard");
    assert!(hz.iter().any(|r| src[r.clone()].contains("triggers-per-rotation")), "no sensors hazard");
}
