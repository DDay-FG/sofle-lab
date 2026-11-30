//! Structure lookup over the CST: layers, behavior nodes, hazard spans.

use crate::DtDocument;
use std::ops::Range;
use tree_sitter::Node;

#[derive(Debug, Clone)]
pub struct LayerNode {
    pub name: String,
    pub display_name: Option<String>,
    pub bindings_span: Option<Range<usize>>,
    pub sensor_bindings_span: Option<Range<usize>>,
    pub node_span: Range<usize>,
}

#[derive(Debug, Clone)]
pub struct BehaviorNode {
    pub label: Option<String>,
    pub name: String,
    pub compatible: Option<String>,
    pub node_span: Range<usize>,
}

/// Top-level `&label { ... }` blocks that must never be edited.
const HAZARD_LABELS: [&str; 5] = ["pinctrl", "spi3", "left_encoder", "right_encoder", "sensors"];

impl DtDocument {
    pub fn keymap_layers(&self) -> Vec<LayerNode> {
        let mut layers = Vec::new();
        if let Some(keymap) = self.find_node_with_compatible("zmk,keymap") {
            let mut cursor = keymap.walk();
            for child in keymap.named_children(&mut cursor) {
                if child.kind() != "node" {
                    continue;
                }
                let name = self.node_name_text(&child).unwrap_or_default();
                layers.push(LayerNode {
                    display_name: self.string_property(&child, "display-name"),
                    bindings_span: self.cells_value_span(&child, "bindings"),
                    sensor_bindings_span: self.cells_value_span(&child, "sensor-bindings"),
                    node_span: child.byte_range(),
                    name,
                });
            }
        }
        layers
    }

    pub fn behavior_nodes(&self) -> Vec<BehaviorNode> {
        let mut out = Vec::new();
        self.walk_nodes(self.tree.root_node(), &mut |n| {
            if n.kind() == "node" {
                if let Some(label_node) = n.child_by_field_name("label") {
                    out.push(BehaviorNode {
                        label: Some(self.text(&label_node).to_string()),
                        name: self.node_name_text(n).unwrap_or_default(),
                        compatible: self.string_property(n, "compatible"),
                        node_span: n.byte_range(),
                    });
                }
            }
        });
        out
    }

    pub fn hazard_spans(&self) -> Vec<Range<usize>> {
        let mut out = Vec::new();
        let root = self.tree.root_node();
        let mut cursor = root.walk();
        for child in root.named_children(&mut cursor) {
            if child.kind() != "node" {
                continue;
            }
            if let Some(name) = child.child_by_field_name("name") {
                if name.kind() == "reference" {
                    if let Some(label) = name.child_by_field_name("label") {
                        if HAZARD_LABELS.contains(&self.text(&label)) {
                            out.push(child.byte_range());
                        }
                    }
                }
            }
        }
        out
    }

    /// Spans of every `< ... >` cells group of a property on the node with
    /// the given label, angle brackets excluded, in source order. Encoder
    /// behaviors use two groups: `bindings = <cw>, <ccw>;`.
    pub fn labeled_node_cells_spans(&self, label: &str, prop: &str) -> Vec<Range<usize>> {
        let mut out = Vec::new();
        let Some(node_span) = self
            .behavior_nodes()
            .into_iter()
            .find(|b| b.label.as_deref() == Some(label))
            .map(|b| b.node_span)
        else {
            return out;
        };
        let mut target = None;
        self.walk_nodes(self.tree.root_node(), &mut |n| {
            if n.kind() == "node" && n.byte_range() == node_span {
                target = Some(*n);
            }
        });
        let Some(node) = target else { return out };
        let Some(p) = self.property_node(&node, prop) else { return out };
        let mut cursor = p.walk();
        for child in p.named_children(&mut cursor) {
            if child.kind() != "integer_cells" {
                continue;
            }
            let mut range = child.byte_range();
            let text = &self.source[range.clone()];
            if text.starts_with('<') {
                range.start += 1;
            }
            if text.ends_with('>') {
                range.end -= 1;
            }
            out.push(range);
        }
        out
    }

    // ---- helpers ----

    fn text(&self, node: &Node) -> &str {
        &self.source[node.byte_range()]
    }

    fn walk_nodes<'a>(&'a self, node: Node<'a>, f: &mut impl FnMut(&Node<'a>)) {
        f(&node);
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.walk_nodes(child, f);
        }
    }

    fn node_name_text(&self, node: &Node) -> Option<String> {
        node.child_by_field_name("name").map(|n| self.text(&n).to_string())
    }

    fn find_node_with_compatible(&self, compatible: &str) -> Option<Node<'_>> {
        let mut found = None;
        self.walk_nodes(self.tree.root_node(), &mut |n| {
            if found.is_none()
                && n.kind() == "node"
                && self.string_property(n, "compatible").as_deref() == Some(compatible)
            {
                found = Some(*n);
            }
        });
        found
    }

    fn property_node<'a>(&self, node: &Node<'a>, prop: &str) -> Option<Node<'a>> {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            if child.kind() == "property" {
                if let Some(name) = child.child_by_field_name("name") {
                    if self.text(&name) == prop {
                        return Some(child);
                    }
                }
            }
        }
        None
    }

    fn string_property(&self, node: &Node, prop: &str) -> Option<String> {
        let p = self.property_node(node, prop)?;
        let value = p.child_by_field_name("value")?;
        if value.kind() == "string_literal" {
            Some(self.text(&value).trim_matches('"').to_string())
        } else {
            None
        }
    }

    /// Span of the first `< ... >` cells value of a property, angle brackets excluded.
    fn cells_value_span(&self, node: &Node, prop: &str) -> Option<Range<usize>> {
        let p = self.property_node(node, prop)?;
        let value = p.child_by_field_name("value")?;
        if value.kind() != "integer_cells" {
            return None;
        }
        let mut range = value.byte_range();
        let text = &self.source[range.clone()];
        if text.starts_with('<') {
            range.start += 1;
        }
        if text.ends_with('>') {
            range.end -= 1;
        }
        Some(range)
    }
}
