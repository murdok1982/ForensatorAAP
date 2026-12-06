//! Deterministic JSON serialization.
//!
//! Manifests and custody events are hashed and signed over their canonical
//! form. Object keys are sorted, there are no insignificant whitespace bytes,
//! and floating point values are rejected so that platform-specific formatting
//! cannot change a signature.

use serde::Serialize;
use serde_json::{Map, Value};

use crate::error::{CoreError, Result};

pub fn canonicalize(value: &Value) -> Result<Value> {
    match value {
        Value::Object(map) => {
            let mut sorted = Map::new();
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for key in keys {
                sorted.insert(key.clone(), canonicalize(&map[key])?);
            }
            Ok(Value::Object(sorted))
        }
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(canonicalize(item)?);
            }
            Ok(Value::Array(out))
        }
        Value::Number(number) => {
            if number.is_f64() {
                return Err(CoreError::Validation(
                    "floating point numbers are not permitted in canonical documents".to_string(),
                ));
            }
            Ok(value.clone())
        }
        _ => Ok(value.clone()),
    }
}

pub fn to_canonical_string<T: Serialize>(value: &T) -> Result<String> {
    let raw = serde_json::to_value(value)?;
    let canonical = canonicalize(&raw)?;
    Ok(serde_json::to_string(&canonical)?)
}

pub fn to_canonical_bytes<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    Ok(to_canonical_string(value)?.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn object_keys_are_sorted_recursively() {
        let value = json!({"z": 1, "a": {"y": true, "b": "x"}});
        let text = to_canonical_string(&value).unwrap();
        assert_eq!(text, r#"{"a":{"b":"x","y":true},"z":1}"#);
    }

    #[test]
    fn key_insertion_order_does_not_change_output() {
        let a = json!({"alpha": 1, "beta": 2, "gamma": 3});
        let b = json!({"gamma": 3, "alpha": 1, "beta": 2});
        assert_eq!(
            to_canonical_string(&a).unwrap(),
            to_canonical_string(&b).unwrap()
        );
    }

    #[test]
    fn floats_are_rejected() {
        let value = json!({"ratio": 1.5});
        assert!(to_canonical_string(&value).is_err());
    }

    #[test]
    fn arrays_keep_order() {
        let value = json!([3, 1, 2]);
        assert_eq!(to_canonical_string(&value).unwrap(), "[3,1,2]");
    }
}
