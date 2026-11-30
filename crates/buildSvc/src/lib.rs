//! Firmware builds inside the zmk-build-arm container, plus flash helpers.

use serde::{Deserialize, Serialize};
use std::io::BufRead;
use std::path::{Path, PathBuf};

pub mod flash;

// zmk-docker tags track Zephyr versions; zmk v0.3 builds on Zephyr 3.5,
// matching build-user-config.yml@v0.3 CI. :stable's newer west failed on
// this west.yml's pinned zephyr SHA.
pub const DOCKER_IMAGE: &str = "zmkfirmware/zmk-build-arm:3.5";

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("build.yaml: {0}")]
    Yaml(String),
    #[error("{0}")]
    Other(String),
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    pub board: String,
    pub shield: String,
    pub snippet: Option<String>,
    pub cmake_args: Vec<String>,
    pub artifact_name: String,
}

#[derive(Debug, Deserialize)]
struct RawBuildYaml {
    include: Vec<RawTarget>,
}

#[derive(Debug, Deserialize)]
struct RawTarget {
    board: String,
    shield: Option<String>,
    snippet: Option<String>,
    #[serde(rename = "cmake-args")]
    cmake_args: Option<String>,
    #[serde(rename = "artifact-name")]
    artifact_name: Option<String>,
}

pub fn parse_targets(build_yaml: &str) -> Result<Vec<Target>, BuildError> {
    let raw: RawBuildYaml =
        serde_yaml::from_str(build_yaml).map_err(|e| BuildError::Yaml(e.to_string()))?;
    Ok(raw
        .include
        .into_iter()
        .map(|r| {
            let shield = r.shield.unwrap_or_default();
            let artifact_name = r
                .artifact_name
                .unwrap_or_else(|| shield.split_whitespace().next().unwrap_or(&r.board).to_string());
            Target {
                board: r.board,
                cmake_args: r
                    .cmake_args
                    .map(|s| s.split_whitespace().map(str::to_string).collect())
                    .unwrap_or_default(),
                snippet: r.snippet,
                shield,
                artifact_name,
            }
        })
        .collect())
}

#[derive(Debug, Deserialize)]
struct WestFile {
    manifest: WestManifest,
}

#[derive(Debug, Deserialize)]
struct WestManifest {
    #[serde(default)]
    remotes: Vec<WestRemote>,
    #[serde(default)]
    projects: Vec<WestProject>,
    #[serde(default)]
    defaults: Option<WestDefaults>,
}

#[derive(Debug, Deserialize)]
struct WestDefaults {
    remote: Option<String>,
}

#[derive(Debug, Deserialize)]
struct WestRemote {
    name: String,
    #[serde(rename = "url-base")]
    url_base: String,
}

#[derive(Debug, Deserialize)]
struct WestProject {
    name: String,
    remote: Option<String>,
    revision: Option<String>,
    path: Option<String>,
    #[serde(rename = "repo-path")]
    repo_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShaPin {
    pub path: String,
    pub url: String,
    pub sha: String,
}

/// Projects west.yml pins to a bare commit SHA. The build images ship west
/// 1.2, which cannot fetch a SHA that no branch or tag reaches; these get
/// pre-seeded with a direct `git fetch` before `west update` runs.
pub fn sha_pins(west_yml: &str) -> Result<Vec<ShaPin>, BuildError> {
    let parsed: WestFile =
        serde_yaml::from_str(west_yml).map_err(|e| BuildError::Yaml(e.to_string()))?;
    let m = parsed.manifest;
    let default_remote = m.defaults.and_then(|d| d.remote);
    let mut out = Vec::new();
    for p in m.projects {
        let Some(rev) = p.revision else { continue };
        let is_sha = rev.len() == 40 && rev.chars().all(|c| c.is_ascii_hexdigit());
        if !is_sha {
            continue;
        }
        let remote_name = p.remote.or_else(|| default_remote.clone());
        let Some(base) = m
            .remotes
            .iter()
            .find(|r| Some(&r.name) == remote_name.as_ref())
            .map(|r| r.url_base.clone())
        else {
            continue;
        };
        let repo = p.repo_path.unwrap_or_else(|| p.name.clone());
        out.push(ShaPin {
            path: p.path.unwrap_or(p.name),
            url: format!("{base}/{repo}"),
            sha: rev,
        });
    }
    Ok(out)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DockerStatus {
    pub installed: bool,
    pub daemon_running: bool,
}

pub fn docker_status() -> DockerStatus {
    let installed = std::process::Command::new("docker")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    let daemon_running = installed
        && std::process::Command::new("docker")
            .args(["version", "--format", "{{.Server.Version}}"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
    DockerStatus { installed, daemon_running }
}

/// Full docker argv for one target.
///
/// Layout inside the container: the cached west workspace is /workspace;
/// the repo's config/ directory (which holds west.yml with `self: path:
/// config`) mounts at /workspace/config; the repo root mounts read-only at
/// /repo and enters the build as ZMK_EXTRA_MODULES, the same way ZMK's
/// build-user-config workflow treats a config repo carrying zephyr/module.yml.
pub fn build_command(t: &Target, workspace: &Path, repo: &Path, pins: &[ShaPin]) -> Vec<String> {
    let preseed: String = pins
        .iter()
        .map(|p| {
            format!(
                "[ -d {path}/.git ] || git init -q {path}; git -C {path} fetch --depth 1 {url} {sha} || true; ",
                path = p.path,
                url = p.url,
                sha = p.sha
            )
        })
        .collect();
    let west_build = format!(
        "{preseed}[ -d .west ] || west init -l config; west update && west zephyr-export && west build -s zmk/app -d build/{artifact} -b {board}{snippet} -- -DSHIELD=\"{shield}\" -DZMK_CONFIG=/workspace/config -DZMK_EXTRA_MODULES=/repo{cmake}",
        artifact = t.artifact_name,
        board = t.board,
        snippet = t
            .snippet
            .as_ref()
            .map(|s| format!(" -S {s}"))
            .unwrap_or_default(),
        shield = t.shield,
        cmake = t
            .cmake_args
            .iter()
            .map(|a| format!(" {a}"))
            .collect::<String>(),
    );
    vec![
        "docker".into(),
        "run".into(),
        "--rm".into(),
        "-v".into(),
        format!("{}:/workspace", workspace.display()),
        "-v".into(),
        format!("{}:/workspace/config", repo.join("config").display()),
        "-v".into(),
        format!("{}:/repo:ro", repo.display()),
        "-w".into(),
        "/workspace".into(),
        DOCKER_IMAGE.into(),
        "bash".into(),
        "-lc".into(),
        west_build,
    ]
}

/// Run the build, streaming every output line, then stage the UF2.
pub fn run_build(
    t: &Target,
    workspace: &Path,
    repo: &Path,
    artifacts_dir: &Path,
    mut on_line: impl FnMut(String),
) -> Result<PathBuf, BuildError> {
    std::fs::create_dir_all(workspace).map_err(|e| BuildError::Other(e.to_string()))?;
    std::fs::create_dir_all(artifacts_dir).map_err(|e| BuildError::Other(e.to_string()))?;
    let pins = std::fs::read_to_string(repo.join("config").join("west.yml"))
        .ok()
        .and_then(|y| sha_pins(&y).ok())
        .unwrap_or_default();
    let argv = build_command(t, workspace, repo, &pins);
    let mut child = std::process::Command::new(&argv[0])
        .args(&argv[1..])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| BuildError::Other(format!("cannot start docker: {e}")))?;

    let stderr = child.stderr.take().unwrap();
    let stderr_thread = std::thread::spawn(move || {
        let mut lines = Vec::new();
        for line in std::io::BufReader::new(stderr).lines().map_while(Result::ok) {
            lines.push(line);
        }
        lines
    });
    if let Some(stdout) = child.stdout.take() {
        for line in std::io::BufReader::new(stdout).lines().map_while(Result::ok) {
            on_line(line);
        }
    }
    let stderr_lines = stderr_thread.join().unwrap_or_default();
    for l in &stderr_lines {
        on_line(format!("! {l}"));
    }
    let status = child.wait().map_err(|e| BuildError::Other(e.to_string()))?;
    if !status.success() {
        return Err(BuildError::Other(format!(
            "build failed ({}): {}",
            status,
            stderr_lines.last().cloned().unwrap_or_default()
        )));
    }
    let built = workspace
        .join("build")
        .join(&t.artifact_name)
        .join("zephyr")
        .join("zmk.uf2");
    if !built.exists() {
        return Err(BuildError::Other(format!(
            "build finished but {} is missing",
            built.display()
        )));
    }
    let staged = artifacts_dir.join(format!("{}.uf2", t.artifact_name));
    std::fs::copy(&built, &staged).map_err(|e| BuildError::Other(e.to_string()))?;
    Ok(staged)
}
