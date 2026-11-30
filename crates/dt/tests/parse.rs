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
fn parses_real_keymap_with_zero_error_nodes() {
    let src = fixture("sofle.keymap");
    let doc = DtDocument::parse(src.clone()).unwrap();
    assert_eq!(doc.source(), src);
    assert!(
        doc.error_spans().is_empty(),
        "error spans: {:?}",
        doc.error_spans()
    );
}

#[test]
fn parses_both_overlays_with_zero_error_nodes() {
    for f in ["sofle_left.overlay", "sofle_right.overlay"] {
        let doc = DtDocument::parse(fixture(f)).unwrap();
        assert!(doc.error_spans().is_empty(), "{f}: {:?}", doc.error_spans());
    }
}

#[test]
fn reports_error_spans_on_garbage() {
    let doc = DtDocument::parse("/ { broken = ; }".into()).unwrap();
    assert!(!doc.error_spans().is_empty());
}

#[test]
fn sha256_is_stable_hex() {
    let doc = DtDocument::parse("/ { };".into()).unwrap();
    let h = doc.sha256();
    assert_eq!(h.len(), 64);
    assert_eq!(h, DtDocument::parse("/ { };".into()).unwrap().sha256());
}
