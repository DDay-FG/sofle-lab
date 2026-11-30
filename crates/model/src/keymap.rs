//! Serializable keymap model the UI consumes.

use crate::bindings::parse_entries;
use dt::DtDocument;
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum ModelError {
    #[error("no zmk,keymap node found")]
    NoKeymap,
    #[error("layer {0} has no bindings")]
    NoBindings(String),
    #[error("no layer with id {0}")]
    NoSuchLayer(u8),
    #[error("layer has no key {0}")]
    NoSuchKey(u16),
    #[error("a binding must look like `&behavior [params]`, got: {0}")]
    BadBindingText(String),
    #[error("no encoder behavior labeled {0}")]
    NoSuchEncoder(String),
    #[error("encoder {0} does not have a cw/ccw pair")]
    BadEncoderShape(String),
    #[error(transparent)]
    Dt(#[from] dt::DtError),
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeymapModel {
    pub layers: Vec<Layer>,
    pub encoders: Vec<EncoderBinding>,
    pub hazards: Vec<HazardInfo>,
    pub file_sha256: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EncoderBinding {
    pub label: String,
    pub cw: String,
    pub ccw: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Layer {
    pub id: u8,
    pub name: String,
    pub display_name: String,
    pub bindings: Vec<KeyBinding>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyBinding {
    pub index: u16,
    pub behavior: String,
    pub params: Vec<String>,
    pub text: String,
    pub span_start: usize,
    pub span_end: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HazardInfo {
    pub start: usize,
    pub end: usize,
    pub excerpt: String,
}

fn validate_binding_text(new_text: &str) -> Result<&str, ModelError> {
    let text = new_text.trim();
    let valid = text.starts_with('&')
        && text.len() > 1
        && !text.contains(['<', '>', ';', '{', '}'])
        && text
            .chars()
            .nth(1)
            .map(|c| c.is_ascii_alphabetic() || c == '_')
            .unwrap_or(false);
    if valid {
        Ok(text)
    } else {
        Err(ModelError::BadBindingText(new_text.to_string()))
    }
}

/// Replace one binding entry, returning the edited document.
pub fn set_binding(
    doc: &DtDocument,
    layer_id: u8,
    index: u16,
    new_text: &str,
) -> Result<DtDocument, ModelError> {
    let text = validate_binding_text(new_text)?;
    let layers = doc.keymap_layers();
    let layer = layers
        .get(layer_id as usize)
        .ok_or(ModelError::NoSuchLayer(layer_id))?;
    let span = layer
        .bindings_span
        .clone()
        .ok_or_else(|| ModelError::NoBindings(layer.name.clone()))?;
    let entries = parse_entries(&doc.source()[span.clone()], span.start);
    let entry = entries
        .get(index as usize)
        .ok_or(ModelError::NoSuchKey(index))?;
    Ok(doc.splice(entry.span.clone(), text)?)
}

#[derive(Debug, Clone)]
pub struct BindingEdit {
    pub layer_id: u8,
    pub index: u16,
    pub new_text: String,
}

#[derive(Debug, Clone)]
pub struct EncoderEdit {
    pub label: String,
    pub cw: String,
    pub ccw: String,
}

/// Apply a batch of key and encoder edits in one pass, returning the edited
/// document. Spans are recomputed after every splice; hazard and error
/// guards apply to each step.
pub fn apply_edits(
    doc: &DtDocument,
    binding_edits: &[BindingEdit],
    encoder_edits: &[EncoderEdit],
) -> Result<DtDocument, ModelError> {
    let mut cur = DtDocument::parse(doc.source().to_string())?;
    for e in binding_edits {
        cur = set_binding(&cur, e.layer_id, e.index, &e.new_text)?;
    }
    for e in encoder_edits {
        let cw = validate_binding_text(&e.cw)?.to_string();
        let ccw = validate_binding_text(&e.ccw)?.to_string();
        for (group, text) in [(0usize, cw), (1usize, ccw)] {
            let spans = cur.labeled_node_cells_spans(&e.label, "bindings");
            if spans.is_empty() {
                return Err(ModelError::NoSuchEncoder(e.label.clone()));
            }
            if spans.len() != 2 {
                return Err(ModelError::BadEncoderShape(e.label.clone()));
            }
            cur = cur.splice(spans[group].clone(), &text)?;
        }
    }
    Ok(cur)
}

fn encoders(doc: &DtDocument) -> Vec<EncoderBinding> {
    let src = doc.source();
    doc.behavior_nodes()
        .into_iter()
        .filter(|b| b.compatible.as_deref() == Some("zmk,behavior-sensor-rotate-dynamic"))
        .filter_map(|b| {
            let label = b.label?;
            let spans = doc.labeled_node_cells_spans(&label, "bindings");
            if spans.len() != 2 {
                return None;
            }
            Some(EncoderBinding {
                cw: src[spans[0].clone()].trim().to_string(),
                ccw: src[spans[1].clone()].trim().to_string(),
                label,
            })
        })
        .collect()
}

pub fn build(doc: &DtDocument) -> Result<KeymapModel, ModelError> {
    let layer_nodes = doc.keymap_layers();
    if layer_nodes.is_empty() {
        return Err(ModelError::NoKeymap);
    }
    let src = doc.source();
    let mut layers = Vec::with_capacity(layer_nodes.len());
    for (i, l) in layer_nodes.iter().enumerate() {
        let span = l
            .bindings_span
            .clone()
            .ok_or_else(|| ModelError::NoBindings(l.name.clone()))?;
        let entries = parse_entries(&src[span.clone()], span.start);
        let bindings = entries
            .into_iter()
            .enumerate()
            .map(|(idx, e)| KeyBinding {
                index: idx as u16,
                text: src[e.span.clone()].to_string(),
                behavior: e.behavior,
                params: e.params,
                span_start: e.span.start,
                span_end: e.span.end,
            })
            .collect();
        layers.push(Layer {
            id: i as u8,
            name: l.name.clone(),
            display_name: l.display_name.clone().unwrap_or_else(|| l.name.clone()),
            bindings,
        });
    }
    let hazards = doc
        .hazard_spans()
        .into_iter()
        .map(|r| {
            let excerpt = src[r.clone()].lines().next().unwrap_or("").trim().to_string();
            HazardInfo { start: r.start, end: r.end, excerpt }
        })
        .collect();
    Ok(KeymapModel {
        layers,
        encoders: encoders(doc),
        hazards,
        file_sha256: doc.sha256(),
    })
}
