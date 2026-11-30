use soflelab_lib::usb::{sofle_product_from_ioreg, usb_modem_ports};

#[cfg(target_os = "macos")]
#[test]
fn real_ioreg_parses_live_usb_bus_cleanly() {
    let out = std::process::Command::new("ioreg")
        .args(["-p", "IOUSB", "-l"])
        .output()
        .expect("ioreg runs on macOS");
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    match sofle_product_from_ioreg(&text) {
        None => {}
        Some(name) => assert!(name.to_ascii_lowercase().contains("sofle")),
    }
}

#[test]
fn derived_ioreg_line_with_the_board_is_found() {
    let derived = r#"
    | |   "USB Address" = 4
    | |   "USB Product Name" = "Sofle"
    | |   "USB Vendor Name" = "CODEKEEB"
"#;
    assert_eq!(sofle_product_from_ioreg(derived).as_deref(), Some("Sofle"));
}

#[test]
fn modem_ports_filter_and_sort() {
    let entries = vec![
        "tty.Bluetooth-Incoming-Port".to_string(),
        "cu.usbmodem2101".to_string(),
        "cu.Bluetooth-Incoming-Port".to_string(),
        "cu.usbmodem1101".to_string(),
    ];
    assert_eq!(
        usb_modem_ports(&entries),
        vec!["/dev/cu.usbmodem1101".to_string(), "/dev/cu.usbmodem2101".to_string()]
    );
}
