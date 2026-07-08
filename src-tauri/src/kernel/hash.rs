use serde::Serialize;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub trait CanonicalHash {
    /// Computes a stable, deterministic SHA-256 hash by canonicalizing the serialized format.
    fn canonical_hash(&self) -> String;
}

impl<T: Serialize> CanonicalHash for T {
    fn canonical_hash(&self) -> String {
        // Serialize to generic Value
        let value = serde_json::to_value(self).unwrap_or(Value::Null);

        // Recursively sort all maps
        let canonical_value = sort_json_value(value);

        // Serialize without whitespace
        let serialized = serde_json::to_string(&canonical_value).unwrap_or_default();

        // Compute SHA-256
        let mut hasher = Sha256::new();
        hasher.update(serialized.as_bytes());
        let result = hasher.finalize();

        result.iter().map(|b| format!("{:02x}", b)).collect()
    }
}

/// Recursively convert all JSON Objects (which are order-dependent)
/// into BTreeMaps to ensure stable, alphabetical key ordering.
fn sort_json_value(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut sorted_map = Map::new();
            // Sort keys by collecting into a BTreeMap first
            let mut btree = BTreeMap::new();
            for (k, v) in map {
                btree.insert(k, sort_json_value(v));
            }
            // Insert back into serde_json::Map in sorted order
            for (k, v) in btree {
                sorted_map.insert(k, v);
            }
            Value::Object(sorted_map)
        }
        Value::Array(arr) => {
            let sorted_arr = arr.into_iter().map(sort_json_value).collect();
            Value::Array(sorted_arr)
        }
        _ => value, // primitives stay as is
    }
}
