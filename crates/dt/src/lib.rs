//! Lossless devicetree engine.
//!
//! Holds the exact source bytes plus a tree-sitter CST. Edits happen by byte
//! splicing (later tasks); nothing here ever reformats or regenerates text.

use sha2::{Digest, Sha256};
use std::ops::Range;

mod query;
pub use query::{BehaviorNode, LayerNode};

#[derive(Debug, thiserror::Error)]
pub enum DtError {
    #[error("parse failed: {0}")]
    Parse(String),
    #[error("io: {0}")]
    Io(String),
    #[error("the edit touches a protected hardware block")]
    HazardSpan,
    #[error("the edit makes the file unparseable")]
    IntroducesErrors(Vec<Range<usize>>),
}

pub struct DtDocument {
    source: String,
    tree: tree_sitter::Tree,
}

impl DtDocument {
    pub fn parse(source: String) -> Result<DtDocument, DtError> {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&tree_sitter_devicetree::LANGUAGE.into())
            .map_err(|e| DtError::Parse(format!("language load: {e}")))?;
        let tree = parser
            .parse(&source, None)
            .ok_or_else(|| DtError::Parse("parser returned nothing".into()))?;
        Ok(DtDocument { source, tree })
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    /// Byte ranges of every ERROR or MISSING node.
    pub fn error_spans(&self) -> Vec<Range<usize>> {
        let mut spans = Vec::new();
        let mut cursor = self.tree.walk();
        collect_errors(&mut cursor, &mut spans);
        spans
    }

    /// Replace `range` with `replacement`, returning a new document.
    ///
    /// Refuses edits that intersect a hazard span or that leave the file with
    /// more parse errors than before. Bytes outside `range` are untouched by
    /// construction.
    pub fn splice(&self, range: Range<usize>, replacement: &str) -> Result<DtDocument, DtError> {
        if self
            .hazard_spans()
            .iter()
            .any(|h| range.start < h.end && h.start < range.end)
        {
            return Err(DtError::HazardSpan);
        }
        let mut next = String::with_capacity(self.source.len() + replacement.len());
        next.push_str(&self.source[..range.start]);
        next.push_str(replacement);
        next.push_str(&self.source[range.end..]);
        let out = DtDocument::parse(next)?;
        let before = self.error_spans().len();
        let after = out.error_spans();
        if after.len() > before {
            return Err(DtError::IntroducesErrors(after));
        }
        Ok(out)
    }

    /// Debug helper: the CST as an s-expression.
    pub fn debug_sexp(&self) -> String {
        self.tree.root_node().to_sexp()
    }

    pub fn sha256(&self) -> String {
        let mut h = Sha256::new();
        h.update(self.source.as_bytes());
        let out = h.finalize();
        out.iter().map(|b| format!("{b:02x}")).collect()
    }
}

fn collect_errors(cursor: &mut tree_sitter::TreeCursor, spans: &mut Vec<Range<usize>>) {
    let node = cursor.node();
    if node.is_error() || node.is_missing() {
        spans.push(node.byte_range());
    }
    if cursor.goto_first_child() {
        loop {
            collect_errors(cursor, spans);
            if !cursor.goto_next_sibling() {
                break;
            }
        }
        cursor.goto_parent();
    }
}
