# sofle-lab

`sofle-lab` is a local desktop studio for ZMK Sofle Choc wireless RGB keyboards. It edits devicetree keymaps losslessly in place, builds firmware inside Docker, flashes UF2 artifacts to mounted bootloader volumes, stages explicit git commits, and counts aggregate keystrokes locally on macOS.

Most visual keymap tools parse a keymap into JSON and regenerate the file on save. That drops comments, macros, and custom hardware overrides. `sofle-lab` edits individual byte ranges inside a `tree-sitter-devicetree` concrete syntax tree so every comment, preprocessor directive, and hardware block outside the edited key stays byte-for-byte identical.

## Architecture

```mermaid
flowchart LR
  subgraph Workspace["Rust Workspace (5 Crates + Tauri Host)"]
    DT["crates/dt\nLossless tree-sitter-devicetree\nCST parser & byte splicer"]
    MODEL["crates/model\nKeymap, bindings, encoders\n& firmware bit packing"]
    BUILD["crates/buildSvc\nDocker ZMK arm32 builder\n& NICENANO UF2 flasher"]
    GIT["crates/gitSvc\nExplicit status, diff,\ncommit & push (libgit2)"]
    COUNTER["crates/counter\nmacOS IOHIDManager daemon\n& SQLite count store"]
    TAURI["src-tauri\nTauri v2 IPC commands,\nsettings & USB detection"]
  end

  UI["src/ (React + TypeScript + Vite)\nSplit-board SVG, BehaviorPicker,\nTweaks, Build, Git & Counter views"]
  DISK["ZMK Firmware Repo or\nBundled Sample Keymap"]

  DISK --> DT
  DT --> MODEL
  MODEL --> TAURI
  BUILD --> TAURI
  GIT --> TAURI
  COUNTER --> TAURI
  TAURI --> UI
```

| Crate / Path | Responsibility |
| :--- | :--- |
| `crates/dt` | Parses `.keymap` and `.overlay` files into a `tree-sitter-devicetree` CST, locates layers and labeled behaviors, indexes protected hardware blocks, and performs guarded byte splices. |
| `crates/model` | Tokenizes `< ... >` binding lists with absolute byte spans, builds the serializable UI model, applies atomic batches of key and encoder edits, and packs RGB FX / Unicode / macro wire formats. |
| `crates/buildSvc` | Parses `build.yaml` target matrices and `west.yml` commit-SHA pins, streams `zmkfirmware/zmk-build-arm:3.5` Docker builds, and copies `.uf2` images to the `NICENANO` bootloader volume. |
| `crates/gitSvc` | Exposes working-tree status, unified diffs, explicit-path commits via `git2`, and manual `git push origin HEAD`. Never auto-commits, resets, or stages unnamed files. |
| `crates/counter` | Optional macOS `launchd` helper (`sofleLabCounter`) that listens via `IOHIDManager` and flushes per-minute aggregate key counts to SQLite. |
| `src-tauri` | Tauri v2 command host, repo-path resolution (`SOFLE_LAB_REPO`, saved `settings.json`, or bundled sample), SHA-256 conflict guard, and `ioreg` USB detection. |
| `src/` | React 18 and TypeScript UI rendering the 60-key staggered Sofle layout, searchable keycode picker, multi-edit tweak presets, live Docker build logs, git diff panel, and counter controls. |

## Engineering Decisions

### Lossless CST Byte Splicing

`DtDocument` holds the raw source string alongside its `tree-sitter-devicetree` syntax tree. When a user changes a single binding or applies a multi-key tweak batch, `crates/model` resolves the exact byte range of each `&behavior [params]` entry (excluding surrounding whitespace and comments) and splices only those bytes. Macro tokens such as `RA(E)` and `RGBFX_HUE_UP(0)` stay intact inside balanced parentheses, and every untouched byte in the file remains identical.

### Protected Hardware Blocks (`HazardSpan`)

ZMK Sofle Choc RGB variants keep board-critical hardware overrides inside `sofle.keymap` because the keymap loads after shield overlays. Deleting or corrupting those blocks disables underglow LEDs or breaks 30-detent encoder calibration. `DtDocument::hazard_spans` indexes five top-level reference blocks (`&pinctrl`, `&spi3`, `&left_encoder`, `&right_encoder`, and `&sensors`) as read-only spans. Any splice intersecting one of those byte ranges fails with `DtError::HazardSpan`, and the Board view displays all protected spans at the bottom of the window.

### Syntax Rollback and SHA-256 Conflict Guard

Every splice reparses the candidate buffer before returning. If the new syntax tree contains more `ERROR` or `MISSING` nodes than the original document, `DtDocument::splice` rejects the edit with `DtError::IntroducesErrors` and leaves disk untouched. On write, `src-tauri` verifies the on-disk file's SHA-256 digest against the digest loaded in the UI so concurrent edits from an external editor or git checkout are rejected cleanly. Validated edits write to a sibling temporary file and replace `sofle.keymap` via atomic rename.

### Pinned Zephyr SHA Pre-Seeding

ZMK v0.3 build images ship `west` 1.2. That version cannot fetch a bare 40-character commit SHA when no branch or tag points to it. `build_svc::sha_pins` scans `config/west.yml` for pinned commit revisions and prepends a shallow `git fetch --depth 1` for each pinned project inside `zmkfirmware/zmk-build-arm:3.5` before running `west update` and `west build`.

### Aggregate-Only Key Telemetry

`sofleLabCounter` tracks per-key usage across keyboards and apps for layout analysis. Its SQLite schema keys rows on `(minuteUtc, device, app, keyUsage)` and increments an integer counter `n`. Key ordering, typed text, and window titles are never stored, and all counts stay on disk under `~/Library/Application Support/sofleLab/counts.db`.

## Quickstart

Prerequisites: Rust stable toolchain, Node.js 22+, `pnpm` 12+, and macOS for the native Tauri shell and optional HID counter. Docker Desktop is required only when building firmware `.uf2` images.

Run the full Rust workspace test suite (48 tests across all 6 crates):

```bash
cargo test --workspace
```

Install frontend dependencies, typecheck, and build the web bundle:

```bash
pnpm install --frozen-lockfile
pnpm exec tsc --noEmit
pnpm build
```

Launch the desktop app in development mode:

```bash
pnpm tauri dev
```

On first launch without a configured ZMK checkout, `sofle-lab` seeds a writable sample workspace from [`examples/sample-sofle.keymap`](examples/sample-sofle.keymap) into `~/Library/Application Support/sofleLab/sample-repo/` so you can inspect layers, test binding edits, and apply tweaks immediately. To open your own ZMK repository, enter its path in the top bar or launch with `SOFLE_LAB_REPO`:

```bash
SOFLE_LAB_REPO=/path/to/your-zmk-config pnpm tauri dev
```

You can also point `SOFLE_LAB_REPO` directly at a single `.keymap` file (such as `examples/sample-sofle.keymap`).

## Configuration and Local Data

Repository resolution follows three levels of precedence:

1. `SOFLE_LAB_REPO` environment variable (overrides saved settings while set)
2. Saved `repoPath` inside `~/Library/Application Support/sofleLab/settings.json` (editable from the app bar)
3. Bundled writable sample workspace at `~/Library/Application Support/sofleLab/sample-repo/`

Additional environment overrides for the optional counter helper:

- `SOFLELAB_DB`: custom SQLite database path for `sofleLabCounter`
- `SOFLELAB_COUNTER_BIN`: explicit path to the compiled `sofleLabCounter` binary during installation

All runtime state stays local under `~/Library/Application Support/sofleLab/`: `settings.json`, `sample-repo/`, `counts.db`, `artifacts/`, `zmkWorkspace/`, `bin/`, and `logs/`. To remove the optional key counter manually on macOS (or click "Stop and remove" in the Counter view):

```bash
launchctl bootout gui/$(id -u)/dev.soflelab.counter
rm -f ~/Library/LaunchAgents/dev.soflelab.counter.plist
```

## Verification

Verified locally with zero failures:

```text
cargo test --workspace
  buildSvc     4 passed
  counter      2 passed
  dt          12 passed (parse: 4, query: 5, splice: 3)
  gitSvc       2 passed
  model       19 passed (applyEdits: 3, bindings: 5, editKeymap: 4, keymap: 1, packing: 6)
  soflelab-app 9 passed (commands: 6, usb: 3)
  total       48 passed, 0 failed

cargo build -p counter --bin sofleLabCounter   # macOS IOKit/AppKit daemon
pnpm install --frozen-lockfile && pnpm exec tsc --noEmit && pnpm build
```

## License

MIT. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
