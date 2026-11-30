use build_svc::{build_command, parse_targets, sha_pins};
use std::path::Path;

fn fixture_yaml() -> String {
    std::fs::read_to_string(format!(
        "{}/../../fixtures/build.yaml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn fixture_west() -> String {
    std::fs::read_to_string(format!(
        "{}/../../fixtures/west.yml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn west_sha_pins_found_for_zephyr_only() {
    let pins = sha_pins(&fixture_west()).unwrap();
    assert_eq!(pins.len(), 1, "{pins:?}");
    assert_eq!(pins[0].path, "zephyr");
    assert_eq!(pins[0].url, "https://github.com/zmkfirmware/zephyr");
    assert_eq!(pins[0].sha, "0fa4cc26d8b1e5243570ccc0f7f66c4c428d2961");
}

#[test]
fn parses_the_three_real_targets() {
    let t = parse_targets(&fixture_yaml()).unwrap();
    assert_eq!(t.len(), 3);
    assert_eq!(t[0].artifact_name, "sofle_left");
    assert_eq!(t[0].shield, "sofle_left nice_oled");
    assert_eq!(t[0].snippet.as_deref(), Some("studio-rpc-usb-uart"));
    assert_eq!(t[0].cmake_args, vec!["-DCONFIG_ZMK_STUDIO=y"]);
    assert_eq!(t[1].artifact_name, "sofle_right");
    assert!(t[1].snippet.is_none());
    assert_eq!(t[2].artifact_name, "settings_reset");
}

#[test]
fn build_command_shapes_the_docker_call() {
    let t = &parse_targets(&fixture_yaml()).unwrap()[0];
    let pins = sha_pins(&fixture_west()).unwrap();
    let argv = build_command(t, Path::new("/ws"), Path::new("/myrepo"), &pins);
    assert_eq!(argv[0], "docker");
    assert!(argv.contains(&"/ws:/workspace".to_string()));
    assert!(argv.contains(&"/myrepo/config:/workspace/config".to_string()));
    assert!(argv.contains(&"/myrepo:/repo:ro".to_string()));
    let script = argv.last().unwrap();
    assert!(
        script.contains(
            "git -C zephyr fetch --depth 1 https://github.com/zmkfirmware/zephyr 0fa4cc26d8b1e5243570ccc0f7f66c4c428d2961"
        ),
        "{script}"
    );
    assert!(script.contains("[ -d .west ] || west init -l config"), "{script}");
    assert!(script.contains("west zephyr-export"), "{script}");
    assert!(script.contains("-S studio-rpc-usb-uart"), "{script}");
    assert!(script.contains("-DSHIELD=\"sofle_left nice_oled\""), "{script}");
    assert!(script.contains("-DZMK_CONFIG=/workspace/config"), "{script}");
    assert!(script.contains("-DZMK_EXTRA_MODULES=/repo"), "{script}");
    assert!(script.contains("-DCONFIG_ZMK_STUDIO=y"), "{script}");
    assert!(script.contains("build/sofle_left"), "{script}");

    let reset = &parse_targets(&fixture_yaml()).unwrap()[2];
    let argv = build_command(reset, Path::new("/ws"), Path::new("/myrepo"), &[]);
    assert!(!argv.last().unwrap().contains("-S "), "{}", argv.last().unwrap());
}

#[test]
fn bootloader_volume_matcher() {
    use build_svc::flash::find_bootloader_volume;
    assert_eq!(
        find_bootloader_volume(&["Macintosh HD".into(), "NICENANO".into()]),
        Some("NICENANO".into())
    );
    assert_eq!(find_bootloader_volume(&["Macintosh HD".into()]), None);
}
