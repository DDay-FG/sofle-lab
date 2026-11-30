# Security Policy

## Scope and Trust Model

sofle-lab runs locally on the user's machine. It makes no outbound network requests on its own; network access occurs only when the user explicitly clicks Push (delegated to system `git`) or triggers a Docker ZMK build (which pulls firmware dependencies inside the `zmkfirmware/zmk-build-arm:3.5` container).

### Keymap Write Guards

- `crates/dt` parses keymap files into a `tree-sitter-devicetree` concrete syntax tree and rejects any edit intersecting protected hardware blocks (`&pinctrl`, `&spi3`, `&left_encoder`, `&right_encoder`, `&sensors`) with `DtError::HazardSpan`.
- Every splice reparses the resulting file and refuses changes that introduce syntax errors (`DtError::IntroducesErrors`).
- Every write from the desktop app verifies the file's SHA-256 hash against the version loaded into the UI before performing an atomic temp-file rename.

### Key Counter Privacy Boundary

The optional `sofleLabCounter` launchd helper requires the macOS Input Monitoring permission (`IOHIDManager`). It stores only aggregate counts per UTC minute, keyboard bucket (`sofle`, `internal`, `other`), frontmost application bundle identifier, and USB HID usage code inside `~/Library/Application Support/sofleLab/counts.db`. It never stores key sequences, typed text, or window titles.

## Reporting a Vulnerability

If you find a security issue, open a private security advisory on GitHub with reproduction steps. Do not post exploit details in public issues before a fix is available.
