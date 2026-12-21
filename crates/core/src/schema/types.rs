use thiserror::Error;

/// One property a type defines: its key, its format (`text`, `objects`, ...), and
/// its section on the type (`featured` shows it in the header, `hidden` keeps it
/// out of the object; `None` is the body).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyDef {
    pub key: String,
    pub format: String,
    pub section: Option<String>,
}

impl PropertyDef {
    #[must_use]
    pub fn new(key: &str, format: &str) -> Self {
        Self {
            key: key.to_owned(),
            format: format.to_owned(),
            section: None,
        }
    }

    #[must_use]
    pub fn with_section(mut self, section: &str) -> Self {
        self.section = Some(section.to_owned());
        self
    }
}

/// A schema change step 0 makes in the target space. Each one runs only after the
/// user has approved it (DESIGN.md section 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaStep {
    /// Creates a property in the space, named by its key.
    CreateProperty { key: String, format: String },
    /// Adds a property to a type that already exists in the target. `section` is
    /// the source's section for it, if any.
    AddProperty {
        type_key: String,
        key: String,
        format: String,
        section: Option<String>,
    },
    /// Creates a type with these properties, each with its section. Every key in
    /// `properties` is created before this step. `plural_name` is the source's plural
    /// name, if it has one.
    CreateType {
        key: String,
        name: String,
        properties: Vec<PropertyDef>,
        plural_name: Option<String>,
    },
}

/// Why step 0 cannot plan a change. Each one stops the move before any copy.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SchemaError {
    /// The target space has a property with this key in another format.
    #[error("property {key} is {have} in the target and {want} in the source")]
    FormatClash {
        key: String,
        have: String,
        want: String,
    },
    /// The property must be created, but this format needs options, which the
    /// API calls are not wired for yet.
    #[error("property {key} has format {format}, which cannot be created yet")]
    Unsupported { key: String, format: String },
    /// The type conflicts. Phase two handles it, not step 0.
    #[error("the type conflicts in the target on {}", keys.join(", "))]
    Conflict { keys: Vec<String> },
}
