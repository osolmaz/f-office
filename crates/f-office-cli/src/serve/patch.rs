//! Pure-Rust RFC 6902 JSON Patch diff and apply for `AppState` synchronization.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// One RFC 6902 JSON Patch operation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub(crate) enum PatchOp {
    /// Adds a value at `path`.
    Add {
        /// RFC 6901 JSON Pointer.
        path: String,
        /// Value to insert.
        value: Value,
    },
    /// Replaces the existing value at `path`.
    Replace {
        /// RFC 6901 JSON Pointer.
        path: String,
        /// Replacement value.
        value: Value,
    },
    /// Removes the value at `path`.
    Remove {
        /// RFC 6901 JSON Pointer.
        path: String,
    },
}

/// Escapes one JSON Pointer token according to RFC 6901 (`~` -> `~0`, `/` -> `~1`).
#[must_use]
pub(crate) fn escape_pointer(token: &str) -> String {
    let mut out = String::with_capacity(token.len());
    for ch in token.chars() {
        match ch {
            '~' => out.push_str("~0"),
            '/' => out.push_str("~1"),
            other => out.push(other),
        }
    }
    out
}

/// Joins a parent JSON Pointer with one escaped child token.
#[must_use]
fn child_path(base: &str, token: &str) -> String {
    let escaped = escape_pointer(token);
    format!("{base}/{escaped}")
}

/// Computes a minimal RFC 6902 patch transforming `before` into `after`.
///
/// Objects are diffed key-by-key so ID-keyed maps emit O(changed keys) operations.
/// Arrays are replaced atomically when they differ (since `AppState` keeps arrays short).
#[must_use]
pub(crate) fn diff_values(before: &Value, after: &Value) -> Vec<PatchOp> {
    let mut ops = Vec::new();
    diff_recursive("", before, after, &mut ops);
    ops
}

fn diff_recursive(path: &str, before: &Value, after: &Value, ops: &mut Vec<PatchOp>) {
    if before == after {
        return;
    }
    if let (Value::Object(old_map), Value::Object(new_map)) = (before, after) {
        diff_objects(path, old_map, new_map, ops);
        return;
    }
    ops.push(PatchOp::Replace {
        path: path.to_owned(),
        value: after.clone(),
    });
}

fn diff_objects(
    base: &str,
    old_map: &Map<String, Value>,
    new_map: &Map<String, Value>,
    ops: &mut Vec<PatchOp>,
) {
    for key in old_map.keys() {
        if !new_map.contains_key(key) {
            ops.push(PatchOp::Remove {
                path: child_path(base, key),
            });
        }
    }
    for (key, new_val) in new_map {
        let next = child_path(base, key);
        match old_map.get(key) {
            None => ops.push(PatchOp::Add {
                path: next,
                value: new_val.clone(),
            }),
            Some(old_val) => diff_recursive(&next, old_val, new_val, ops),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn unescape_pointer(token: &str) -> String {
        token.replace("~1", "/").replace("~0", "~")
    }

    fn apply_one(root: &mut Value, op: &PatchOp) -> bool {
        let path = match op {
            PatchOp::Add { path, .. }
            | PatchOp::Replace { path, .. }
            | PatchOp::Remove { path } => path.as_str(),
        };
        if path.is_empty() {
            if let PatchOp::Replace { value, .. } = op {
                *root = value.clone();
                return true;
            }
            return false;
        }
        let Some(rest) = path.strip_prefix('/') else {
            return false;
        };
        let parts: Vec<String> = rest.split('/').map(unescape_pointer).collect();
        let Some((leaf, parents)) = parts.split_last() else {
            return false;
        };
        let mut cursor = root;
        for part in parents {
            let Some(next) = cursor.as_object_mut().and_then(|map| map.get_mut(part)) else {
                return false;
            };
            cursor = next;
        }
        let Some(obj) = cursor.as_object_mut() else {
            return false;
        };
        match op {
            PatchOp::Add { value, .. } | PatchOp::Replace { value, .. } => {
                obj.insert(leaf.clone(), value.clone());
                true
            }
            PatchOp::Remove { .. } => obj.remove(leaf).is_some(),
        }
    }

    #[test]
    fn diff_round_trips_nested_maps_and_escaped_keys() {
        let before = json!({
            "documents": {
                "a/b~c": { "rev": "1", "error": null },
                "removed": { "rev": "0" }
            },
            "tab_order": ["a/b~c", "removed"]
        });
        let after = json!({
            "documents": {
                "a/b~c": { "rev": "2", "error": "bad" },
                "added": { "rev": "3" }
            },
            "tab_order": ["a/b~c", "added"]
        });
        let ops = diff_values(&before, &after);
        assert!(ops.iter().any(|op| matches!(
            op,
            PatchOp::Replace { path, .. } if path == "/documents/a~1b~0c/rev"
        )));
        let mut patched = before.clone();
        for op in &ops {
            assert!(apply_one(&mut patched, op));
        }
        assert_eq!(patched, after);
        assert_eq!(diff_values(&after, &after), Vec::new());
    }
}
