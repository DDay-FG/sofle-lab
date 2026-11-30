//! Tokenizer for devicetree `bindings = < ... >` cell lists.
//!
//! Splits the text into `&behavior PARAM ...` entries with absolute byte
//! spans, skipping comments. Spans run from the `&` through the last param
//! token; comments and whitespace never belong to a span.

use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub struct BindingEntry {
    /// Behavior reference without the leading `&`.
    pub behavior: String,
    /// Raw parameter tokens, verbatim (macros like `RA(E)` stay one token).
    pub params: Vec<String>,
    /// Absolute byte span (base_offset applied), `&` through last param.
    pub span: Range<usize>,
}

pub fn parse_entries(text: &str, base_offset: usize) -> Vec<BindingEntry> {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut entries: Vec<BindingEntry> = Vec::new();

    while i < len {
        i = skip_ws_and_comments(bytes, i);
        if i >= len {
            break;
        }
        if bytes[i] != b'&' {
            // Stray token outside an entry (should not happen in valid maps);
            // skip it so one oddity cannot derail the rest of the list.
            i = skip_token(bytes, i);
            continue;
        }
        let start = i;
        i += 1; // consume &
        let name_start = i;
        while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
            i += 1;
        }
        let behavior = text[name_start..i].to_string();
        let mut params = Vec::new();
        let mut end = i;

        loop {
            let next = skip_ws_and_comments(bytes, i);
            if next >= len || bytes[next] == b'&' {
                i = next;
                break;
            }
            let tok_start = next;
            let tok_end = skip_token(bytes, next);
            params.push(text[tok_start..tok_end].to_string());
            end = tok_end;
            i = tok_end;
        }

        entries.push(BindingEntry {
            behavior,
            params,
            span: base_offset + start..base_offset + end,
        });
    }
    entries
}

/// Advance past one token: a non-whitespace run, except that an open paren
/// keeps the token going (across spaces) until its matching close paren.
fn skip_token(bytes: &[u8], mut i: usize) -> usize {
    let len = bytes.len();
    let mut depth = 0usize;
    while i < len {
        let b = bytes[i];
        if depth == 0 && b.is_ascii_whitespace() {
            break;
        }
        match b {
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
    i
}

fn skip_ws_and_comments(bytes: &[u8], mut i: usize) -> usize {
    let len = bytes.len();
    loop {
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(len);
            continue;
        }
        return i;
    }
}
