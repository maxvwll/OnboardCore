//! Reduz os endpoints HID++ a uma linha por unidade no snapshot corrente.
use serde_json::Value;
use std::collections::BTreeMap;
pub fn insert(rows: &mut BTreeMap<String, Value>, path: &str, row: &Value) {
    let key = row["unitKey"].as_str().unwrap_or(path);
    if row["transport"] == "USB" || !rows.contains_key(key) {
        rows.insert(key.to_owned(), row.clone());
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn same_unit_prefers_cable_in_either_enumeration_order() {
        for links in [["USB", "2.4GHz"], ["2.4GHz", "USB"]] {
            let mut rows = BTreeMap::new();
            for transport in links {
                insert(
                    &mut rows,
                    transport,
                    &json!({"unitKey":"unit-123","transport":transport}),
                );
            }
            assert_eq!(rows.len(), 1);
            assert_eq!(rows["unit-123"]["transport"], "USB");
        }
    }
    #[test]
    fn different_or_unidentified_units_keep_separate_rows() {
        let mut rows = BTreeMap::new();
        for (p, id) in [
            ("a", Some("one")),
            ("b", Some("two")),
            ("c", None),
            ("d", None),
        ] {
            insert(
                &mut rows,
                p,
                &json!({"name":"PRO X","unitKey":id,"transport":"USB"}),
            )
        }
        assert_eq!(rows.len(), 4);
    }
}

// Uma única linha por container físico. Usages ambíguos permanecem explícitos.
pub fn merge_generic(rows: &mut BTreeMap<String, Value>, key: String, row: Value) {
    use serde_json::json;
    use std::collections::btree_map::Entry;
    match rows.entry(key) {
        Entry::Vacant(e) => {
            e.insert(row);
        }
        Entry::Occupied(mut e) => {
            let old = e.get_mut();
            if old["category"] != row["category"] {
                old["category"] = if old["category"] == "Mesa" || row["category"] == "Mesa" {
                    json!("Mesa")
                } else {
                    json!("Entrada")
                };
            }
            if row["mouse"] == true {
                old["mouse"] = json!(true);
            }
            if row["level"].is_number() {
                old["level"] = row["level"].clone();
                old["battery"] = json!(true);
            }
        }
    }
}
#[cfg(test)]
#[test]
fn composite_and_identical_models() {
    use serde_json::json;
    let mut map = BTreeMap::new();
    for (serial, category) in [("a", "Mouse"), ("a", "Teclado"), ("b", "Mouse")] {
        merge_generic(
            &mut map,
            serial.into(),
            json!({"name":"HID","category":category,"mouse":category=="Mouse"}),
        );
    }
    assert_eq!(map.len(), 2);
    assert_eq!(map["a"]["category"], "Entrada");
    assert_eq!(map["a"]["mouse"], true);
}
