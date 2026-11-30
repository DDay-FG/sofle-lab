//! Frontmost application bundle id, for the per-app count dimension.

#[cfg(target_os = "macos")]
pub fn frontmost_bundle_id() -> String {
    use objc2_app_kit::NSWorkspace;
    unsafe {
        let ws = NSWorkspace::sharedWorkspace();
        ws.frontmostApplication()
            .and_then(|a| a.bundleIdentifier())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "unknown".into())
    }
}

#[cfg(not(target_os = "macos"))]
pub fn frontmost_bundle_id() -> String {
    "unknown".into()
}
