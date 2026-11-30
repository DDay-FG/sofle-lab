use dt::DtDocument;
use model::bindings::parse_entries;

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/../../fixtures/{}",
        env!("CARGO_MANIFEST_DIR"),
        name
    ))
    .unwrap()
}

#[test]
fn layer0_has_60_entries_first_is_kp_esc() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let l = &doc.keymap_layers()[0];
    let span = l.bindings_span.clone().unwrap();
    let e = parse_entries(&doc.source()[span.clone()], span.start);
    assert_eq!(e.len(), 60);
    assert_eq!(e[0].behavior, "kp");
    assert_eq!(e[0].params, vec!["ESC"]);
    assert_eq!(&doc.source()[e[0].span.clone()], "&kp ESC");
}

#[test]
fn macro_params_stay_single_tokens() {
    let e = parse_entries("&kp RA(E) &rgbfx RGBFX_HUE_UP(0) &trans", 0);
    assert_eq!(e.len(), 3);
    assert_eq!(e[0].params, vec!["RA(E)"]);
    assert_eq!(e[1].behavior, "rgbfx");
    assert_eq!(e[1].params, vec!["RGBFX_HUE_UP(0)"]);
    assert!(e[2].params.is_empty());
}

#[test]
fn comments_are_skipped_and_never_inside_spans() {
    let text = "&mo 1 /* hold */ &kp SPACE // tap\n&trans";
    let e = parse_entries(text, 100);
    assert_eq!(e.len(), 3);
    assert_eq!(e[0].params, vec!["1"]);
    assert_eq!(&text[e[0].span.start - 100..e[0].span.end - 100], "&mo 1");
    assert_eq!(e[1].params, vec!["SPACE"]);
    assert_eq!(e[2].behavior, "trans");
}

#[test]
fn all_three_layers_have_60_entries() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    for l in doc.keymap_layers() {
        let span = l.bindings_span.unwrap();
        assert_eq!(
            parse_entries(&doc.source()[span.clone()], span.start).len(),
            60,
            "layer {}",
            l.name
        );
    }
}

#[test]
fn sensor_bindings_parse_as_two_refs() {
    let doc = DtDocument::parse(fixture("sofle.keymap")).unwrap();
    let l = &doc.keymap_layers()[0];
    let span = l.sensor_bindings_span.clone().unwrap();
    let e = parse_entries(&doc.source()[span.clone()], span.start);
    assert_eq!(e.len(), 2);
    assert_eq!(e[0].behavior, "enc_l0");
    assert_eq!(e[1].behavior, "enc_r0");
}
