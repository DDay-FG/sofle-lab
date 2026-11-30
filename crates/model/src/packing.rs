//! Bit packing shared with the firmware.
//!
//! rgbfx params: `(zone << 24) | (command << 16) | value`.
//! Unicode cased pairs: low 21 bits hold the lowercase codepoint; bits 21..32
//! hold a SIGNED 11-bit offset to the uppercase form (two's complement,
//! range [-1024, 1023]). Pairs outside that range ship as plain UNICODE steps.
//! Macro step wire format: 5 bytes per step, one type byte then LE u32.

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum PackError {
    #[error("step blob length must divide by 5")]
    BadLength,
}

pub fn pack_rgbfx(zone: u8, command: u8, value: u16) -> u32 {
    ((zone as u32) << 24) | ((command as u32) << 16) | value as u32
}

pub fn unpack_rgbfx(v: u32) -> (u8, u8, u16) {
    ((v >> 24) as u8, (v >> 16) as u8, v as u16)
}

pub fn pack_unicode_pair(lower: u32, upper: u32) -> Option<u32> {
    if lower >= 1 << 21 {
        return None;
    }
    let offset = upper as i64 - lower as i64;
    if !(-1024..=1023).contains(&offset) {
        return None;
    }
    let offset_bits = (offset as i32 as u32) & 0x7FF;
    Some((offset_bits << 21) | lower)
}

pub fn unpack_unicode_pair(v: u32) -> (u32, u32) {
    let lower = v & 0x1F_FFFF;
    let raw = (v >> 21) & 0x7FF;
    // sign-extend 11 bits
    let offset = ((raw << 21) as i32) >> 21;
    let upper = (lower as i64 + offset as i64) as u32;
    (lower, upper)
}

#[derive(Debug, Clone, PartialEq)]
pub struct MacroStep {
    pub step_type: u8,
    pub value: u32,
}

pub fn encode_steps(steps: &[MacroStep]) -> Vec<u8> {
    let mut out = Vec::with_capacity(steps.len() * 5);
    for s in steps {
        out.push(s.step_type);
        out.extend_from_slice(&s.value.to_le_bytes());
    }
    out
}

pub fn decode_steps(blob: &[u8]) -> Result<Vec<MacroStep>, PackError> {
    if !blob.len().is_multiple_of(5) {
        return Err(PackError::BadLength);
    }
    Ok(blob
        .chunks_exact(5)
        .map(|c| MacroStep {
            step_type: c[0],
            value: u32::from_le_bytes([c[1], c[2], c[3], c[4]]),
        })
        .collect())
}
