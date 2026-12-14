//! Single-pass HTML serializer for [`Node<Plain>`] trees.

use crate::host::Plain;
use crate::node::{Element, Node, Value};

/// Render a single [`Node<Plain>`] into an HTML string.
pub fn render_node(node: &Node<Plain>) -> String {
    let mut out = String::new();
    write_node(node, &mut out);
    out
}

/// Render a slice of [`Node<Plain>`] into an HTML string.
pub fn render_nodes(nodes: &[Node<Plain>]) -> String {
    let mut out = String::new();
    for node in nodes {
        write_node(node, &mut out);
    }
    out
}

/// Append the serialized HTML of `node` into `out`.
pub fn write_node(node: &Node<Plain>, out: &mut String) {
    match node {
        Node::Element(el) => write_element(el, out),
        Node::Text(text) => escape_html_into(text, out),
        Node::Slot(nodes) => {
            for child in nodes {
                write_node(child, out);
            }
        }
    }
}

/// Single-pass HTML escape for `<`, `>`, `&`, `"`, and `'`.
pub fn escape_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    escape_html_into(raw, &mut out);
    out
}

fn escape_html_into(raw: &str, out: &mut String) {
    let mut last = 0;
    for (idx, ch) in raw.char_indices() {
        let replacement = match ch {
            '&' => "&amp;",
            '<' => "&lt;",
            '>' => "&gt;",
            '"' => "&quot;",
            '\'' => "&#39;",
            _ => continue,
        };
        if last < idx {
            out.push_str(&raw[last..idx]);
        }
        out.push_str(replacement);
        last = idx + ch.len_utf8();
    }
    if last < raw.len() {
        out.push_str(&raw[last..]);
    }
}

fn write_element(el: &Element<Plain>, out: &mut String) {
    out.push('<');
    out.push_str(el.tag);

    for (name, value) in &el.attributes {
        match value {
            Value::Text(text) => {
                out.push(' ');
                out.push_str(name);
                out.push_str("=\"");
                escape_html_into(text, out);
                out.push('"');
            }
            Value::Flag(flag) => {
                if name.starts_with("aria-") || name.starts_with("data-") {
                    out.push(' ');
                    out.push_str(name);
                    out.push_str(if *flag { "=\"true\"" } else { "=\"false\"" });
                } else if *flag {
                    out.push(' ');
                    out.push_str(name);
                }
            }
        }
    }

    if is_void_element(el.tag) {
        out.push('>');
        return;
    }

    if el.children.is_empty() && is_svg_self_closing_leaf(el.tag) {
        out.push_str("/>");
        return;
    }

    out.push('>');

    // Per HTML Standard §13.1.2.5, a single leading newline immediately
    // following a `<textarea>` start tag is stripped by the HTML parser.
    // Always inserting one `\n` guarantees that values starting with `\n`
    // or `\r\n` round-trip intact.
    if el.tag == "textarea" {
        out.push('\n');
    }

    for child in &el.children {
        write_node(child, out);
    }

    out.push_str("</");
    out.push_str(el.tag);
    out.push('>');
}

fn is_void_element(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "source"
            | "track"
            | "wbr"
    )
}

fn is_svg_self_closing_leaf(tag: &str) -> bool {
    matches!(
        tag,
        "path" | "circle" | "rect" | "line" | "polyline" | "polygon" | "ellipse"
    )
}
