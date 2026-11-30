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
fn splice_changes_only_the_target_range() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let src = doc.source().to_string();
    let at = src.find("&kp ESC").unwrap();
    let out = doc.splice(at..at + "&kp ESC".len(), "&kp GRAVE").unwrap();
    assert_eq!(&out.source()[..at], &src[..at]);
    assert_eq!(
        &out.source()[at + "&kp GRAVE".len()..],
        &src[at + "&kp ESC".len()..]
    );
    assert!(out.error_spans().is_empty());
}

#[test]
fn splice_refuses_hazard_spans() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let at = doc.source().find("steps = <60>").unwrap();
    assert!(matches!(
        doc.splice(at..at + 4, "x"),
        Err(dt::DtError::HazardSpan)
    ));
}

#[test]
fn splice_refuses_error_introducing_edits() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let at = doc.source().find("&kp ESC").unwrap();
    assert!(matches!(
        doc.splice(at..at + 7, "&kp <"),
        Err(dt::DtError::IntroducesErrors(_))
    ));
}
