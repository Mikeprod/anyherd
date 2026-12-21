use std::fmt;

use thiserror::Error;

/// A property value as the TUI needs it. `Other` holds a value the editor
/// cannot write (select, object, date, ...): it is shown, never sent.
#[derive(Debug, Clone, PartialEq)]
pub enum PropertyValue {
    Text(String),
    Number(f64),
    Checkbox(bool),
    Other(String),
}

impl fmt::Display for PropertyValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PropertyValue::Text(text) => write!(f, "{text:?}"),
            PropertyValue::Number(number) => write!(f, "{number}"),
            PropertyValue::Checkbox(checked) => write!(f, "{checked}"),
            PropertyValue::Other(text) => f.write_str(text),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PropertyError {
    #[error("the value is empty")]
    EmptyValue,
    #[error("properties of format `{0}` cannot be edited yet (docs/API-NOTES.md)")]
    UnsupportedFormat(String),
    #[error("`{value}` is not a number for {key}")]
    NotANumber { key: String, value: String },
    #[error("`{value}` is not true or false for {key}")]
    NotABoolean { key: String, value: String },
}

/// Turns the typed text into a value for a property of `format`.
pub fn value_for_format(
    key: &str,
    format: &str,
    text: &str,
) -> Result<PropertyValue, PropertyError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(PropertyError::EmptyValue);
    }
    match format {
        "text" | "url" | "email" | "phone" => Ok(PropertyValue::Text(text.to_owned())),
        "number" => parse_number(key, text),
        "checkbox" => parse_checkbox(key, text),
        other => Err(PropertyError::UnsupportedFormat(other.to_owned())),
    }
}

pub(super) fn parse_number(key: &str, text: &str) -> Result<PropertyValue, PropertyError> {
    text.parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
        .map(PropertyValue::Number)
        .ok_or_else(|| PropertyError::NotANumber {
            key: key.to_owned(),
            value: text.to_owned(),
        })
}

pub(super) fn parse_checkbox(key: &str, text: &str) -> Result<PropertyValue, PropertyError> {
    match text {
        "true" => Ok(PropertyValue::Checkbox(true)),
        "false" => Ok(PropertyValue::Checkbox(false)),
        _ => Err(PropertyError::NotABoolean {
            key: key.to_owned(),
            value: text.to_owned(),
        }),
    }
}
