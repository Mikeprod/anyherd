use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Type,
    Tag,
    Status,
    Name,
    Space,
    Archived,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Contains,
    Equals,
    Flag,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    pub key: Key,
    pub op: Op,
    pub value: String,
    pub negated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Filter {
    pub(super) terms: Vec<Term>,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FilterError {
    #[error("unknown key `{0}`; use type, tag, status, name, space or archived")]
    UnknownKey(String),
    #[error("`{0}` is not key:value, key=value or a flag")]
    NotATerm(String),
    #[error("`{0}` has no value")]
    EmptyValue(String),
    #[error("`{0}` takes no value; write `{0}` or `-{0}`")]
    FlagWithValue(String),
    #[error("type terms cannot be negated")]
    NegatedType,
    #[error("only one type term is allowed")]
    MultipleTypes,
    #[error("unclosed quote")]
    UnclosedQuote,
    #[error("`{0}` filters need the API spike first (docs/API-NOTES.md)")]
    NotAvailable(&'static str),
    #[error("the Bin cannot be combined with a type yet; use archived alone")]
    BinWithType,
    #[error("no type matches `{0}`")]
    NoType(String),
    #[error("`{value}` matches several types {keys:?}; use type=<key>")]
    AmbiguousType { value: String, keys: Vec<String> },
}

pub(super) const ALL_KEYS: [Key; 6] = [
    Key::Type,
    Key::Tag,
    Key::Status,
    Key::Name,
    Key::Space,
    Key::Archived,
];

impl Key {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Key::Type => "type",
            Key::Tag => "tag",
            Key::Status => "status",
            Key::Name => "name",
            Key::Space => "space",
            Key::Archived => "archived",
        }
    }

    pub(super) fn from_name(name: &str) -> Option<Key> {
        ALL_KEYS.into_iter().find(|key| key.name() == name)
    }

    pub(super) fn is_flag(self) -> bool {
        self == Key::Archived
    }

    /// Keys the current backend can evaluate. `type` goes to the server query, and
    /// `archived` selects the Bin (`docs/API-NOTES.md`, "Bin").
    pub(super) fn is_supported(self) -> bool {
        matches!(self, Key::Type | Key::Name | Key::Space | Key::Archived)
    }
}
