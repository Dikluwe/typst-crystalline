//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/loading/xml.md
//! @prompt-hash 3420e392
//! @layer L1
//! @updated 2026-09-30

use super::*;

// ─────────────────────────────────────────────────────────────────────────────
// XML — roxmltree (read-only). Cada elemento → Dict{tag, attrs, children}.
// ─────────────────────────────────────────────────────────────────────────────

pub fn decode_xml(bytes: &[u8]) -> SourceResult<Value> {
    let s = std::str::from_utf8(bytes)
        .map_err(|_| key_diags(Span::detached(), MessageKey::DataNotValidUtf8, vec![]))?;
    let doc = roxmltree::Document::parse(s).map_err(|e| {
        key_diags(
            Span::detached(),
            MessageKey::FailedToParse,
            vec![MessageArg::Name("XML".into()), MessageArg::External(e.to_string())],
        )
    })?;
    // Topo: o elemento-raiz como nó único, num Array (paridade `convert_xml`).
    Ok(Value::Array(vec![xml_node_to_value(doc.root_element())]))
}

fn xml_node_to_value(node: roxmltree::Node) -> Value {
    let mut d = new_dict();
    d.insert(
        "namespace".into(),
        node.tag_name()
            .namespace()
            .map_or(Value::None, |ns| Value::Str(ns.into())),
    );
    d.insert("tag".into(), Value::Str(node.tag_name().name().into()));

    let mut attrs = new_dict();
    for a in node.attributes() {
        attrs.insert(a.name().into(), Value::Str(a.value().into()));
    }
    d.insert("attrs".into(), Value::Dict(attrs));

    let mut children = Vec::new();
    for child in node.children() {
        if child.is_element() {
            children.push(xml_node_to_value(child));
        } else if child.is_text() {
            if let Some(t) = child.text() {
                children.push(Value::Str(t.into()));
            }
        }
    }
    d.insert("children".into(), Value::Array(children));
    Value::Dict(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_xml_root_as_node_array() {
        let Value::Array(nodes) = decode_xml(b"<r>x</r>").unwrap() else {
            panic!("array expected")
        };
        assert_eq!(nodes.len(), 1);
        assert!(matches!(&nodes[0], Value::Dict(_)));
    }

    #[test]
    fn element_dictionaries_carry_their_namespace() {
        let Value::Array(nodes) =
            decode_xml(br#"<r xmlns="urn:a"><f:x xmlns:f="urn:f"/><y/></r>"#).unwrap()
        else {
            panic!("array expected")
        };
        let Value::Dict(root) = &nodes[0] else { panic!("dict expected") };
        assert_eq!(root.keys().next().map(|k| k.as_str()), Some("namespace"));
        assert_eq!(root.get("namespace"), Some(&Value::Str("urn:a".into())));
        let Some(Value::Array(children)) = root.get("children") else {
            panic!("children expected")
        };
        let namespaces: Vec<_> = children
            .iter()
            .map(|child| match child {
                Value::Dict(d) => d.get("namespace").cloned(),
                _ => None,
            })
            .collect();
        assert_eq!(
            namespaces,
            vec![Some(Value::Str("urn:f".into())), Some(Value::Str("urn:a".into()))]
        );
        let Value::Array(plain) = decode_xml(b"<r/>").unwrap() else { panic!() };
        let Value::Dict(plain) = &plain[0] else { panic!() };
        assert_eq!(plain.get("namespace"), Some(&Value::None));
    }
}
