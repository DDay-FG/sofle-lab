use dt::DtDocument;
use model::keymap::{build, set_binding};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/../../fixtures/{}",
        env!("CARGO_MANIFEST_DIR"),
        name
    ))
    .unwrap()
}

#[test]
fn set_binding_changes_exactly_one_entry() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let before = doc.source().to_string();
    let out = set_binding(&doc, 0, 0, "&kp GRAVE").unwrap();
    let m = build(&out).unwrap();
    assert_eq!(m.layers[0].bindings[0].text, "&kp GRAVE");
    assert_eq!(m.layers[0].bindings[1].text, "&kp N1");
    assert_eq!(m.layers[0].bindings.len(), 60);
    // Only one span differs.
    let at = before.find("&kp ESC").unwrap();
    assert_eq!(&out.source()[..at], &before[..at]);
}

#[test]
fn set_binding_rejects_text_without_amp() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    assert!(set_binding(&doc, 0, 0, "kp X").is_err());
    assert!(set_binding(&doc, 0, 0, "&kp <FOO>").is_err());
    assert!(set_binding(&doc, 0, 0, "&").is_err());
}

#[test]
fn set_binding_rejects_bad_addresses() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    assert!(set_binding(&doc, 9, 0, "&trans").is_err());
    assert!(set_binding(&doc, 0, 60, "&trans").is_err());
}

#[test]
fn edited_document_still_has_zero_errors() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let out = set_binding(&doc, 1, 5, "&kp X").unwrap();
    assert!(out.error_spans().is_empty());
}
