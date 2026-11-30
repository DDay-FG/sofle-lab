//! sofleLabCounter: always-on key counter under launchd.
//! Counts per key, per keyboard, per frontmost app. Counts only.

mod frontmost;
mod hid;

use counter::{classify_device, Store};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn now_utc() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn db_path() -> PathBuf {
    if let Ok(p) = std::env::var("SOFLELAB_DB") {
        return PathBuf::from(p);
    }
    let home = std::env::var("HOME").expect("no HOME");
    PathBuf::from(home)
        .join("Library/Application Support/sofleLab")
        .join("counts.db")
}

fn main() {
    let store = Arc::new(Mutex::new(Store::open(&db_path()).expect("cannot open counts.db")));

    {
        let store = store.clone();
        ctrlc::set_handler(move || {
            if let Ok(mut s) = store.lock() {
                let _ = s.flush(now_utc(), "stopped");
            }
            std::process::exit(0);
        })
        .expect("cannot set signal handler");
    }

    {
        let store = store.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(30));
            if let Ok(mut s) = store.lock() {
                let _ = s.flush(now_utc(), "running");
            }
        });
    }

    loop {
        if let Ok(mut s) = store.lock() {
            let _ = s.flush(now_utc(), "running");
        }
        let store_cb = store.clone();
        // Frontmost app, re-read at most once per second, on the event path.
        let mut front_cache: (Instant, String) = (
            Instant::now() - Duration::from_secs(5),
            "unknown".to_string(),
        );
        let result = hid::run_listener(move |ev| {
            if front_cache.0.elapsed() > Duration::from_secs(1) {
                front_cache = (Instant::now(), frontmost::frontmost_bundle_id());
            }
            let device = classify_device(ev.vendor_id, &ev.product);
            if let Ok(mut s) = store_cb.lock() {
                s.bump(now_utc() / 60, device, &front_cache.1, ev.usage);
            }
        });
        match result {
            Err(hid::HidError::NotPermitted) => {
                if let Ok(mut s) = store.lock() {
                    let _ = s.flush(now_utc(), "awaitingPermission");
                }
                std::thread::sleep(Duration::from_secs(60));
            }
            Err(e) => {
                eprintln!("listener error: {e}");
                std::thread::sleep(Duration::from_secs(60));
            }
            Ok(()) => {
                // Run loop ended unexpectedly; restart it.
                std::thread::sleep(Duration::from_secs(5));
            }
        }
    }
}
