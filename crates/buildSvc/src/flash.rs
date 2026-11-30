//! Bootloader-volume flashing: find the NICENANO volume, copy the UF2.

use super::BuildError;
use std::path::Path;

pub fn find_bootloader_volume(volumes: &[String]) -> Option<String> {
    volumes
        .iter()
        .find(|v| v.eq_ignore_ascii_case("NICENANO"))
        .cloned()
}

pub fn list_volumes() -> Vec<String> {
    std::fs::read_dir("/Volumes")
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default()
}

pub fn flash_file(uf2: &Path, volume_root: &Path) -> Result<(), BuildError> {
    let dest = volume_root.join(
        uf2.file_name()
            .ok_or_else(|| BuildError::Other("bad uf2 path".into()))?,
    );
    let bytes = std::fs::read(uf2).map_err(|e| BuildError::Other(format!("read uf2: {e}")))?;
    // The volume unmounts itself the moment the copy lands; errors after the
    // write are expected and fine.
    match std::fs::write(&dest, bytes) {
        Ok(()) => Ok(()),
        Err(e) if !volume_root.exists() => {
            let _ = e;
            Ok(())
        }
        Err(e) => Err(BuildError::Other(format!("copy failed: {e}"))),
    }
}
