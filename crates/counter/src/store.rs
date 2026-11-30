//! Aggregate key-count store. Counts only: no sequences, no text, no titles.

use rusqlite::Connection;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

/// Bucket a keyboard by its HID identity. The Sofle reports its ZMK
/// keyboard name over both USB and BLE; Apple's vendor id covers the
/// built-in keyboard and trackpad.
pub fn classify_device(vendor_id: u32, product: &str) -> &'static str {
    let p = product.to_ascii_lowercase();
    if p.contains("sofle") {
        "sofle"
    } else if vendor_id == 0x05AC || p.contains("apple internal") {
        "internal"
    } else {
        "other"
    }
}

pub struct Store {
    conn: Connection,
    pending: HashMap<(i64, String, String, u16), i64>,
}

impl Store {
    pub fn open(path: &Path) -> Result<Store, StoreError> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS counts(
                minuteUtc INTEGER NOT NULL,
                device TEXT NOT NULL,
                app TEXT NOT NULL,
                keyUsage INTEGER NOT NULL,
                n INTEGER NOT NULL,
                PRIMARY KEY (minuteUtc, device, app, keyUsage)
            );
            CREATE TABLE IF NOT EXISTS heartbeat(
                id INTEGER PRIMARY KEY,
                updatedAtUtc INTEGER NOT NULL,
                state TEXT NOT NULL
            );",
        )?;
        Ok(Store { conn, pending: HashMap::new() })
    }

    pub fn bump(&mut self, minute_utc: i64, device: &str, app: &str, key_usage: u16) {
        *self
            .pending
            .entry((minute_utc, device.to_string(), app.to_string(), key_usage))
            .or_insert(0) += 1;
    }

    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    pub fn flush(&mut self, now_utc: i64, state: &str) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        for ((minute, device, app, usage), n) in self.pending.drain() {
            tx.execute(
                "INSERT INTO counts(minuteUtc, device, app, keyUsage, n)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(minuteUtc, device, app, keyUsage)
                 DO UPDATE SET n = n + excluded.n",
                rusqlite::params![minute, device, app, usage, n],
            )?;
        }
        tx.execute(
            "INSERT INTO heartbeat(id, updatedAtUtc, state) VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET updatedAtUtc = excluded.updatedAtUtc,
                                           state = excluded.state",
            rusqlite::params![now_utc, state],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn total(&self) -> Result<i64, StoreError> {
        Ok(self
            .conn
            .query_row("SELECT COALESCE(SUM(n), 0) FROM counts", [], |r| r.get(0))?)
    }

    pub fn total_since(&self, minute_utc: i64) -> Result<i64, StoreError> {
        Ok(self.conn.query_row(
            "SELECT COALESCE(SUM(n), 0) FROM counts WHERE minuteUtc >= ?1",
            [minute_utc],
            |r| r.get(0),
        )?)
    }

    pub fn heartbeat(&self) -> Result<Option<(i64, String)>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT updatedAtUtc, state FROM heartbeat WHERE id = 1")?;
        let mut rows = stmt.query([])?;
        match rows.next()? {
            Some(row) => Ok(Some((row.get(0)?, row.get(1)?))),
            None => Ok(None),
        }
    }
}
