/// A query's definition as the executor copies it.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryDefinition {
    pub type_key: String,
    pub filters: Vec<serde_json::Value>,
}
