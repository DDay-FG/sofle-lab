use std::fs;
use std::path::Path;

#[test]
fn load_keymap_from_reads_a_repo_layout() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config");
    fs::create_dir_all(&config).unwrap();
    let fixture = format!("{}/../fixtures/sofle.keymap", env!("CARGO_MANIFEST_DIR"));
    fs::copy(fixture, config.join("sofle.keymap")).unwrap();

    let model = soflelab_lib::load_keymap_from(dir.path()).unwrap();
    assert_eq!(model.layers.len(), 3);
    assert_eq!(model.layers[0].bindings.len(), 60);
}

#[test]
fn load_keymap_from_reads_bundled_sample_file_directly() {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/sample-sofle.keymap");
    let model = soflelab_lib::load_keymap_from(&sample).unwrap();
    assert_eq!(model.layers.len(), 3);
    assert_eq!(model.layers[0].display_name, "CODE");
    assert_eq!(model.layers[0].bindings.len(), 60);
    assert_eq!(model.encoders.len(), 6);
    assert!(model.hazards.len() >= 4);
}

#[test]
fn save_binding_in_writes_and_guards_sha() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config");
    fs::create_dir_all(&config).unwrap();
    let fixture = format!("{}/../fixtures/sofle.keymap", env!("CARGO_MANIFEST_DIR"));
    fs::copy(fixture, config.join("sofle.keymap")).unwrap();

    let before = soflelab_lib::load_keymap_from(dir.path()).unwrap();
    let after =
        soflelab_lib::save_binding_in(dir.path(), 0, 0, "&kp GRAVE", &before.file_sha256).unwrap();
    assert_eq!(after.layers[0].bindings[0].text, "&kp GRAVE");

    let on_disk = fs::read_to_string(config.join("sofle.keymap")).unwrap();
    assert!(on_disk.contains("&kp GRAVE"));

    // Stale hash refuses.
    let err = soflelab_lib::save_binding_in(dir.path(), 0, 0, "&kp A", &before.file_sha256)
        .unwrap_err();
    assert!(err.contains("changed outside"), "{err}");
}

#[test]
fn load_keymap_from_reports_missing_file() {
    let dir = tempfile::tempdir().unwrap();
    let err = soflelab_lib::load_keymap_from(dir.path()).unwrap_err();
    assert!(err.contains("cannot read"));
}

#[test]
fn ensure_sample_repo_seeds_runnable_workspace() {
    let dir = tempfile::tempdir().unwrap();
    let root = soflelab_lib::ensure_sample_repo(dir.path()).unwrap();
    assert!(root.join("config/sofle.keymap").exists());
    assert!(root.join("build.yaml").exists());
    assert!(root.join("config/west.yml").exists());

    let model = soflelab_lib::load_keymap_from(&root).unwrap();
    assert_eq!(model.layers.len(), 3);
    assert_eq!(model.layers[0].bindings.len(), 60);
    assert_eq!(model.encoders.len(), 6);
}

#[test]
fn resolve_repo_config_follows_env_settings_sample_precedence() {
    let dir = tempfile::tempdir().unwrap();
    let sample_dir = dir.path().join("sample");
    let custom_settings = soflelab_lib::Settings {
        repo_path: "/tmp/custom-zmk".into(),
    };

    // 1. Env override wins over saved settings and sample.
    let from_env = soflelab_lib::resolve_repo_config(
        Some("/tmp/env-zmk".into()),
        &custom_settings,
        &sample_dir,
    )
    .unwrap();
    assert_eq!(from_env.repo_path, "/tmp/env-zmk");
    assert!(from_env.env_override);
    assert!(!from_env.is_sample);

    // 2. Saved settings win when env override is absent.
    let from_settings =
        soflelab_lib::resolve_repo_config(None, &custom_settings, &sample_dir).unwrap();
    assert_eq!(from_settings.repo_path, "/tmp/custom-zmk");
    assert!(!from_settings.env_override);
    assert!(!from_settings.is_sample);

    // 3. Bundled sample is seeded when neither env nor saved setting is set.
    let from_sample = soflelab_lib::resolve_repo_config(
        None,
        &soflelab_lib::Settings::default(),
        &sample_dir,
    )
    .unwrap();
    assert_eq!(from_sample.repo_path, sample_dir.display().to_string());
    assert!(from_sample.is_sample);
    assert!(sample_dir.join("config/sofle.keymap").exists());
}
