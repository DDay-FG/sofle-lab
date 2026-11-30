//! Live USB presence for the keyboard: parses `ioreg -p IOUSB -l` output
//! and lists CDC serial candidates. Pure functions here; the command wires
//! them to the real system.

/// The keyboard's USB product name, when a Sofle half is attached.
pub fn sofle_product_from_ioreg(ioreg_text: &str) -> Option<String> {
    for line in ioreg_text.lines() {
        if !line.contains("USB Product Name") {
            continue;
        }
        if let Some(value) = line.split('=').nth(1) {
            let name = value.trim().trim_matches('"');
            if name.to_ascii_lowercase().contains("sofle") {
                return Some(name.to_string());
            }
        }
    }
    None
}

/// CDC-ACM serial candidates from a /dev listing (the Studio transport on
/// the left half shows up as cu.usbmodem*).
pub fn usb_modem_ports(dev_entries: &[String]) -> Vec<String> {
    let mut out: Vec<String> = dev_entries
        .iter()
        .filter(|e| e.starts_with("cu.usbmodem"))
        .map(|e| format!("/dev/{e}"))
        .collect();
    out.sort();
    out
}
