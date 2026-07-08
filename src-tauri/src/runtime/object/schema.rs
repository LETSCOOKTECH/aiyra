use serde_json::Value;

pub trait SchemaEvolvable {
    /// Returns the current expected schema version for this object type.
    fn current_version() -> &'static str;

    /// Migrates a serialized JSON object from an older schema version to the current version.
    fn migrate(json: Value, from_version: &str) -> Result<Value, String>;

    /// Validates that the JSON object matches the expected schema structure for the given version.
    fn validate_schema(json: &Value, version: &str) -> Result<(), String>;
}

/// A standard schema enforcement utility that ensures compatibility and migration path execution.
pub struct SchemaEvolution;

impl SchemaEvolution {
    /// Checks a serialized object's schema version and migrates it if necessary.
    pub fn enforce<T: SchemaEvolvable>(
        mut json: Value,
        actual_version: &str,
    ) -> Result<Value, String> {
        let expected_version = T::current_version();

        if actual_version == expected_version {
            T::validate_schema(&json, actual_version)?;
            return Ok(json);
        }

        // Schema evolution migration path
        json = T::migrate(json, actual_version)?;

        T::validate_schema(&json, expected_version)?;

        Ok(json)
    }
}
