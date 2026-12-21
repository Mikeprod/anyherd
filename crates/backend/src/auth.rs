use std::fmt;

use crate::error::{BackendError, Result};

/// An API key. Never printed: `Debug` redacts it (CLAUDE.md rule 5).
#[derive(Clone, PartialEq, Eq)]
pub struct ApiKey(String);

impl ApiKey {
    /// Trims surrounding whitespace and rejects an empty key.
    pub fn new(value: impl AsRef<str>) -> Result<Self> {
        let trimmed = value.as_ref().trim();
        if trimmed.is_empty() {
            return Err(BackendError::Config("API key is empty".into()));
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// The raw key text. Only for building a request header or writing the key
    /// file. Never print or log the result.
    #[must_use]
    pub fn expose_secret(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKey(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_key_is_rejected() {
        assert!(ApiKey::new("").is_err());
        assert!(ApiKey::new("   \n").is_err());
    }

    #[test]
    fn key_is_trimmed() {
        assert_eq!(ApiKey::new("  abc \n").unwrap().expose_secret(), "abc");
    }

    #[test]
    fn debug_never_shows_the_key() {
        let key = ApiKey::new("super-secret-value").unwrap();
        let shown = format!("{key:?}");
        assert!(!shown.contains("super-secret-value"));
        assert!(shown.contains("redacted"));
    }
}
