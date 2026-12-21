use thiserror::Error;

#[derive(Debug, Error)]
pub enum BackendError {
    #[error("request failed: {0}")]
    Transport(#[from] reqwest::Error),

    #[error("API returned {status}: {message}")]
    Status { status: u16, message: String },

    #[error("unexpected response shape: {0}")]
    Decode(#[from] serde_json::Error),

    #[error("backend configuration: {0}")]
    Config(String),

    #[error("the copy has no block {0}, so its link cannot be placed")]
    MissingBlock(String),

    /// A permanent delete refused because the object was created in the app, not
    /// by this API key (403 `not_created_by_this_key`, `docs/API-NOTES.md`, "Bin").
    #[error("the object was created in the app, so this key cannot delete it for good")]
    NotCreatedByKey,
}

pub type Result<T> = std::result::Result<T, BackendError>;

impl BackendError {
    /// The server answered with a 5xx error.
    #[must_use]
    pub fn is_server_error(&self) -> bool {
        matches!(self, BackendError::Status { status, .. } if (500..=599).contains(status))
    }

    /// The server answered 404: the object is not in the space asked.
    #[must_use]
    pub fn is_not_found(&self) -> bool {
        matches!(self, BackendError::Status { status: 404, .. })
    }

    /// The server answered 410: the object was deleted for good and cannot come back.
    #[must_use]
    pub fn is_gone(&self) -> bool {
        matches!(self, BackendError::Status { status: 410, .. })
    }

    /// The server answered that the request itself was wrong or not allowed.
    #[must_use]
    pub fn is_rejected(&self) -> bool {
        matches!(
            self,
            BackendError::Status {
                status: 400 | 401 | 403,
                ..
            }
        )
    }

    /// Nothing answered at the address: Anytype is not running, the port is
    /// wrong, or the connection timed out.
    #[must_use]
    pub fn is_unreachable(&self) -> bool {
        matches!(self, BackendError::Transport(error) if error.is_connect() || error.is_timeout())
    }
}

/// Plain-language meaning of the status codes listed in `docs/API-NOTES.md`.
pub fn describe_status(status: u16) -> &'static str {
    match status {
        400 => "bad request",
        401 => "unauthorized: check the API key",
        403 => "forbidden: no permission for this space",
        404 => "not found",
        410 => "resource was deleted",
        429 => "rate limited",
        500..=599 => "server error",
        _ => "unexpected status",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documented_statuses_have_a_description() {
        assert!(describe_status(401).contains("API key"));
        assert!(describe_status(410).contains("deleted"));
        assert_eq!(describe_status(503), "server error");
        assert_eq!(describe_status(418), "unexpected status");
    }

    fn status(code: u16) -> BackendError {
        BackendError::Status {
            status: code,
            message: String::new(),
        }
    }

    #[test]
    fn gone_is_only_410() {
        assert!(status(410).is_gone());
        assert!(!status(404).is_gone());
        assert!(!status(500).is_gone());
    }

    #[test]
    fn server_errors_are_classified() {
        assert!(status(500).is_server_error());
        assert!(!status(401).is_server_error());
        assert!(!BackendError::Config("x".into()).is_server_error());
    }

    #[test]
    fn rejected_requests_are_classified() {
        assert!(status(400).is_rejected());
        assert!(status(401).is_rejected());
        assert!(status(403).is_rejected());
        assert!(!status(500).is_rejected());
    }

    #[test]
    fn config_errors_are_not_unreachable() {
        assert!(!BackendError::Config("x".into()).is_unreachable());
    }
}
