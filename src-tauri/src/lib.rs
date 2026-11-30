pub mod usb;

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::Emitter;

const ENV_REPO_VAR: &str = "SOFLE_LAB_REPO";
const SAMPLE_KEYMAP: &str = include_str!("../../examples/sample-sofle.keymap");
const SAMPLE_BUILD_YAML: &str = include_str!("../../fixtures/build.yaml");
const SAMPLE_WEST_YML: &str = include_str!("../../fixtures/west.yml");

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub repo_path: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RepoConfig {
    pub repo_path: String,
    pub keymap_path: String,
    pub is_sample: bool,
    pub env_override: bool,
}

pub fn app_data_dir() -> PathBuf {
    dirs::data_dir()
        .expect("no data dir")
        .join("sofleLab")
}

pub fn sample_repo_dir() -> PathBuf {
    app_data_dir().join("sample-repo")
}

/// Seed a writable sample ZMK workspace from the bundled example keymap and
/// build manifests so first-time users can open and edit immediately without a
/// local firmware checkout. Existing files are preserved so edits stick.
pub fn ensure_sample_repo(root: &Path) -> Result<PathBuf, String> {
    let config_dir = root.join("config");
    std::fs::create_dir_all(&config_dir)
        .map_err(|e| format!("cannot create sample dir {}: {e}", config_dir.display()))?;
    let keymap_path = config_dir.join("sofle.keymap");
    if !keymap_path.exists() {
        std::fs::write(&keymap_path, SAMPLE_KEYMAP)
            .map_err(|e| format!("cannot write sample keymap: {e}"))?;
    }
    let build_yaml = root.join("build.yaml");
    if !build_yaml.exists() {
        std::fs::write(&build_yaml, SAMPLE_BUILD_YAML)
            .map_err(|e| format!("cannot write sample build.yaml: {e}"))?;
    }
    let west_yml = config_dir.join("west.yml");
    if !west_yml.exists() {
        std::fs::write(&west_yml, SAMPLE_WEST_YML)
            .map_err(|e| format!("cannot write sample west.yml: {e}"))?;
    }
    Ok(root.to_path_buf())
}

/// Resolve either a ZMK repository directory (`<dir>/config/sofle.keymap`) or
/// a direct `.keymap` file path.
pub fn resolve_keymap_path(repo_or_file: &Path) -> PathBuf {
    if repo_or_file.is_file()
        || repo_or_file
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("keymap"))
    {
        repo_or_file.to_path_buf()
    } else {
        repo_or_file.join("config").join("sofle.keymap")
    }
}

pub fn load_settings_from(path: &Path) -> Settings {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings_to(path: &Path, settings: &Settings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("cannot create settings dir: {e}"))?;
    }
    let body = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(path, body).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Resolve the active repository path in strict priority order:
/// 1. `SOFLE_LAB_REPO` environment variable (if set and non-empty)
/// 2. Saved `repoPath` in `settings.json` (if non-empty)
/// 3. Bundled writable sample workspace seeded on first use
pub fn resolve_repo_config(
    env_override: Option<String>,
    settings: &Settings,
    sample_root: &Path,
) -> Result<RepoConfig, String> {
    if let Some(raw) = env_override {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            let repo = PathBuf::from(trimmed);
            let keymap = resolve_keymap_path(&repo);
            return Ok(RepoConfig {
                repo_path: repo.display().to_string(),
                keymap_path: keymap.display().to_string(),
                is_sample: false,
                env_override: true,
            });
        }
    }

    let saved = settings.repo_path.trim();
    if !saved.is_empty() {
        let repo = PathBuf::from(saved);
        let keymap = resolve_keymap_path(&repo);
        return Ok(RepoConfig {
            repo_path: repo.display().to_string(),
            keymap_path: keymap.display().to_string(),
            is_sample: false,
            env_override: false,
        });
    }

    let sample = ensure_sample_repo(sample_root)?;
    let keymap = resolve_keymap_path(&sample);
    Ok(RepoConfig {
        repo_path: sample.display().to_string(),
        keymap_path: keymap.display().to_string(),
        is_sample: true,
        env_override: false,
    })
}

pub fn load_settings() -> Settings {
    load_settings_from(&app_data_dir().join("settings.json"))
}

fn active_repo_config() -> Result<RepoConfig, String> {
    let env_val = std::env::var(ENV_REPO_VAR).ok();
    let settings = load_settings();
    resolve_repo_config(env_val, &settings, &sample_repo_dir())
}

fn active_repo_path() -> Result<PathBuf, String> {
    Ok(PathBuf::from(active_repo_config()?.repo_path))
}

#[tauri::command]
fn get_repo_config() -> Result<RepoConfig, String> {
    active_repo_config()
}

#[tauri::command]
fn set_repo_path(repo_path: String) -> Result<RepoConfig, String> {
    let trimmed = repo_path.trim();
    if trimmed.is_empty() {
        return use_sample_repo();
    }
    let path = PathBuf::from(trimmed);
    let keymap = resolve_keymap_path(&path);
    if !keymap.exists() {
        return Err(format!(
            "no keymap found at {}; pass a ZMK repo containing config/sofle.keymap or a .keymap file",
            keymap.display()
        ));
    }
    let settings_path = app_data_dir().join("settings.json");
    save_settings_to(&settings_path, &Settings { repo_path: trimmed.to_string() })?;
    active_repo_config()
}

#[tauri::command]
fn use_sample_repo() -> Result<RepoConfig, String> {
    let settings_path = app_data_dir().join("settings.json");
    save_settings_to(&settings_path, &Settings::default())?;
    let sample = ensure_sample_repo(&sample_repo_dir())?;
    let keymap = resolve_keymap_path(&sample);
    Ok(RepoConfig {
        repo_path: sample.display().to_string(),
        keymap_path: keymap.display().to_string(),
        is_sample: true,
        env_override: std::env::var(ENV_REPO_VAR)
            .ok()
            .is_some_and(|v| !v.trim().is_empty()),
    })
}

/// Core of the loadKeymap command, plain function so tests skip Tauri.
pub fn load_keymap_from(repo: &Path) -> Result<model::keymap::KeymapModel, String> {
    let keymap_path = resolve_keymap_path(repo);
    let src = std::fs::read_to_string(&keymap_path)
        .map_err(|e| format!("cannot read {}: {e}", keymap_path.display()))?;
    let doc = dt::DtDocument::parse(src).map_err(|e| e.to_string())?;
    model::keymap::build(&doc).map_err(|e| e.to_string())
}

#[tauri::command]
fn load_keymap(repo_path: Option<String>) -> Result<model::keymap::KeymapModel, String> {
    let repo = match repo_path {
        Some(p) if !p.trim().is_empty() => PathBuf::from(p),
        _ => active_repo_path()?,
    };
    load_keymap_from(&repo)
}

/// Core of the saveBinding command, plain function so tests skip Tauri.
pub fn save_binding_in(
    repo: &Path,
    layer_id: u8,
    index: u16,
    new_text: &str,
    expected_sha256: &str,
) -> Result<model::keymap::KeymapModel, String> {
    let keymap_path = resolve_keymap_path(repo);
    let src = std::fs::read_to_string(&keymap_path)
        .map_err(|e| format!("cannot read {}: {e}", keymap_path.display()))?;
    let doc = dt::DtDocument::parse(src).map_err(|e| e.to_string())?;
    if doc.sha256() != expected_sha256 {
        return Err("the file changed outside sofleLab; reload before editing".into());
    }
    let edited =
        model::keymap::set_binding(&doc, layer_id, index, new_text).map_err(|e| e.to_string())?;
    let tmp = keymap_path.with_extension("keymap.sofleLabTmp");
    std::fs::write(&tmp, edited.source()).map_err(|e| format!("write failed: {e}"))?;
    std::fs::rename(&tmp, &keymap_path).map_err(|e| format!("rename failed: {e}"))?;
    model::keymap::build(&edited).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_binding(
    layer_id: u8,
    index: u16,
    new_text: String,
    expected_sha256: String,
) -> Result<model::keymap::KeymapModel, String> {
    let repo = active_repo_path()?;
    save_binding_in(&repo, layer_id, index, &new_text, &expected_sha256)
}

#[tauri::command]
fn git_status() -> Result<Vec<git_svc::FileStatus>, String> {
    git_svc::status(&active_repo_path()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn git_diff() -> Result<String, String> {
    git_svc::diff_workdir(&active_repo_path()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn git_commit(paths: Vec<String>, message: String) -> Result<String, String> {
    git_svc::commit_paths(&active_repo_path()?, &paths, &message).map_err(|e| e.to_string())
}

#[tauri::command]
fn git_push() -> Result<String, String> {
    git_svc::push_head(&active_repo_path()?).map_err(|e| e.to_string())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BindingEditIn {
    layer_id: u8,
    index: u16,
    new_text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EncoderEditIn {
    label: String,
    cw: String,
    ccw: String,
}

#[tauri::command]
fn apply_edits(
    binding_edits: Vec<BindingEditIn>,
    encoder_edits: Vec<EncoderEditIn>,
    expected_sha256: String,
) -> Result<model::keymap::KeymapModel, String> {
    let repo = active_repo_path()?;
    let keymap_path = resolve_keymap_path(&repo);
    let src = std::fs::read_to_string(&keymap_path)
        .map_err(|e| format!("cannot read {}: {e}", keymap_path.display()))?;
    let doc = dt::DtDocument::parse(src).map_err(|e| e.to_string())?;
    if doc.sha256() != expected_sha256 {
        return Err("the file changed outside sofleLab; reload before editing".into());
    }
    let binds: Vec<model::keymap::BindingEdit> = binding_edits
        .into_iter()
        .map(|e| model::keymap::BindingEdit {
            layer_id: e.layer_id,
            index: e.index,
            new_text: e.new_text,
        })
        .collect();
    let encs: Vec<model::keymap::EncoderEdit> = encoder_edits
        .into_iter()
        .map(|e| model::keymap::EncoderEdit { label: e.label, cw: e.cw, ccw: e.ccw })
        .collect();
    let edited = model::keymap::apply_edits(&doc, &binds, &encs).map_err(|e| e.to_string())?;
    let tmp = keymap_path.with_extension("keymap.sofleLabTmp");
    std::fs::write(&tmp, edited.source()).map_err(|e| format!("write failed: {e}"))?;
    std::fs::rename(&tmp, &keymap_path).map_err(|e| format!("rename failed: {e}"))?;
    model::keymap::build(&edited).map_err(|e| e.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UsbStatus {
    sofle_connected: bool,
    product: Option<String>,
    serial_ports: Vec<String>,
}

#[tauri::command]
fn usb_status() -> UsbStatus {
    let ioreg = std::process::Command::new("ioreg")
        .args(["-p", "IOUSB", "-l"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let product = usb::sofle_product_from_ioreg(&ioreg);
    let dev: Vec<String> = std::fs::read_dir("/dev")
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default();
    UsbStatus {
        sofle_connected: product.is_some(),
        product,
        serial_ports: usb::usb_modem_ports(&dev),
    }
}

#[tauri::command]
fn docker_status() -> build_svc::DockerStatus {
    build_svc::docker_status()
}

#[tauri::command]
fn start_docker() -> Result<(), String> {
    std::process::Command::new("open")
        .args(["-a", "Docker"])
        .status()
        .map_err(|e| e.to_string())
        .and_then(|s| if s.success() { Ok(()) } else { Err("open -a Docker failed".into()) })
}

#[tauri::command]
fn list_targets() -> Result<Vec<build_svc::Target>, String> {
    let repo = active_repo_path()?;
    let yaml = std::fs::read_to_string(repo.join("build.yaml"))
        .map_err(|e| format!("cannot read build.yaml: {e}"))?;
    build_svc::parse_targets(&yaml).map_err(|e| e.to_string())
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct BuildDone {
    ok: bool,
    artifact: Option<String>,
    error: Option<String>,
}

#[tauri::command]
fn run_build(app: tauri::AppHandle, artifact_name: String) -> Result<(), String> {
    let repo = active_repo_path()?;
    let yaml = std::fs::read_to_string(repo.join("build.yaml"))
        .map_err(|e| format!("cannot read build.yaml: {e}"))?;
    let targets = build_svc::parse_targets(&yaml).map_err(|e| e.to_string())?;
    let target = targets
        .into_iter()
        .find(|t| t.artifact_name == artifact_name)
        .ok_or_else(|| format!("no target named {artifact_name}"))?;
    let workspace = app_data_dir().join("zmkWorkspace");
    let artifacts = app_data_dir().join("artifacts");
    std::thread::spawn(move || {
        let emit_line = |line: String| {
            let _ = app.emit("build://log", line);
        };
        let result = build_svc::run_build(&target, &workspace, &repo, &artifacts, emit_line);
        let done = match result {
            Ok(path) => BuildDone {
                ok: true,
                artifact: Some(path.display().to_string()),
                error: None,
            },
            Err(e) => BuildDone { ok: false, artifact: None, error: Some(e.to_string()) },
        };
        let _ = app.emit("build://done", done);
    });
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ArtifactInfo {
    name: String,
    path: String,
}

#[tauri::command]
fn list_artifacts() -> Vec<ArtifactInfo> {
    let dir = app_data_dir().join("artifacts");
    std::fs::read_dir(dir)
        .map(|rd| {
            let mut v: Vec<ArtifactInfo> = rd
                .filter_map(|e| e.ok())
                .filter(|e| e.path().extension().is_some_and(|x| x == "uf2"))
                .map(|e| ArtifactInfo {
                    name: e.file_name().to_string_lossy().to_string(),
                    path: e.path().display().to_string(),
                })
                .collect();
            v.sort_by(|a, b| a.name.cmp(&b.name));
            v
        })
        .unwrap_or_default()
}

#[tauri::command]
fn bootloader_volume() -> Option<String> {
    build_svc::flash::find_bootloader_volume(&build_svc::flash::list_volumes())
}

#[tauri::command]
fn flash_artifact(path: String) -> Result<(), String> {
    let volume = build_svc::flash::find_bootloader_volume(&build_svc::flash::list_volumes())
        .ok_or("no bootloader volume; double-tap reset on the half you want to flash")?;
    build_svc::flash::flash_file(Path::new(&path), Path::new(&format!("/Volumes/{volume}")))
        .map_err(|e| e.to_string())
}

const COUNTER_LABEL: &str = "dev.soflelab.counter";

fn counter_plist_path() -> PathBuf {
    dirs::home_dir()
        .expect("no home")
        .join("Library/LaunchAgents")
        .join(format!("{COUNTER_LABEL}.plist"))
}

fn counter_bin_candidates() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(p) = std::env::var("SOFLELAB_COUNTER_BIN") {
        v.push(PathBuf::from(p));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            v.push(dir.join("sofleLabCounter"));
            v.push(dir.join("../Resources/sofleLabCounter"));
        }
    }
    // Dev builds: the workspace target dir, baked at compile time.
    v.push(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/release/sofleLabCounter"),
    );
    v
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CounterStatus {
    installed: bool,
    state: String,
    heartbeat_fresh: bool,
    day_count: i64,
}

fn now_utc() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[tauri::command]
fn counter_status() -> Result<CounterStatus, String> {
    let installed = counter_plist_path().exists();
    let db = app_data_dir().join("counts.db");
    if !db.exists() {
        return Ok(CounterStatus {
            installed,
            state: if installed { "starting".into() } else { "notInstalled".into() },
            heartbeat_fresh: false,
            day_count: 0,
        });
    }
    let store = counter::Store::open(&db).map_err(|e| e.to_string())?;
    let now = now_utc();
    let hb = store.heartbeat().map_err(|e| e.to_string())?;
    let (state, fresh) = match hb {
        Some((at, state)) => (state, now - at < 90),
        None => ("starting".into(), false),
    };
    let day_count = store.total_since((now - 86_400) / 60).map_err(|e| e.to_string())?;
    Ok(CounterStatus {
        installed,
        state: if installed { state } else { "notInstalled".into() },
        heartbeat_fresh: fresh,
        day_count,
    })
}

#[tauri::command]
fn counter_install() -> Result<(), String> {
    let src = counter_bin_candidates()
        .into_iter()
        .find(|p| p.exists())
        .ok_or("counter binary not found; run: cargo build --release -p counter")?;
    let bin_dir = app_data_dir().join("bin");
    std::fs::create_dir_all(&bin_dir).map_err(|e| e.to_string())?;
    let bin = bin_dir.join("sofleLabCounter");
    std::fs::copy(&src, &bin).map_err(|e| format!("copy counter binary: {e}"))?;
    let logs = app_data_dir().join("logs");
    std::fs::create_dir_all(&logs).map_err(|e| e.to_string())?;
    let plist_path = counter_plist_path();
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>{COUNTER_LABEL}</string>
  <key>ProgramArguments</key><array><string>{bin}</string></array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>StandardOutPath</key><string>{log}</string>
  <key>StandardErrorPath</key><string>{log}</string>
</dict>
</plist>
"#,
        bin = bin.display(),
        log = logs.join("counter.log").display(),
    );
    std::fs::write(&plist_path, plist).map_err(|e| e.to_string())?;
    let out = std::process::Command::new("bash")
        .args([
            "-c",
            "launchctl bootout \"gui/$(id -u)/$1\" 2>/dev/null; launchctl bootstrap \"gui/$(id -u)\" \"$2\"",
            "_",
            COUNTER_LABEL,
        ])
        .arg(&plist_path)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).to_string())
    }
}

#[tauri::command]
fn counter_uninstall() -> Result<(), String> {
    let _ = std::process::Command::new("bash")
        .args([
            "-c",
            "launchctl bootout \"gui/$(id -u)/$1\" 2>/dev/null; true",
            "_",
            COUNTER_LABEL,
        ])
        .output();
    let _ = std::fs::remove_file(counter_plist_path());
    Ok(())
}

#[tauri::command]
fn open_input_monitoring() -> Result<(), String> {
    std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent")
        .status()
        .map_err(|e| e.to_string())
        .map(|_| ())
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_repo_config,
            set_repo_path,
            use_sample_repo,
            load_keymap,
            save_binding,
            git_status,
            git_diff,
            git_commit,
            git_push,
            docker_status,
            start_docker,
            list_targets,
            run_build,
            list_artifacts,
            bootloader_volume,
            flash_artifact,
            counter_status,
            counter_install,
            counter_uninstall,
            open_input_monitoring,
            usb_status,
            apply_edits
        ])
        .run(tauri::generate_context!())
        .expect("error while running sofleLab");
}
