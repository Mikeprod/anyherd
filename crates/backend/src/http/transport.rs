use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderName, HeaderValue, AUTHORIZATION};

use serde::de::DeserializeOwned;

use crate::auth::ApiKey;

use crate::error::{describe_status, BackendError, Result};

/// Types that the plain object list was seen to leave out (not yet recorded in
/// `docs/API-NOTES.md`): they are found by a search on each key.
pub(super) const UNLISTED_TYPES: [&str; 3] = ["file", "collection", "query"];

pub(super) const PAGE_SIZE: usize = 100;

pub(super) const TIMEOUT: Duration = Duration::from_secs(10);

pub(super) const VERSION_HEADER: HeaderName = HeaderName::from_static("anytype-version");

/// The boundary of the one multipart body this client sends (file uploads).
pub(super) const FILE_BOUNDARY: &str = "anyterm-file-boundary";

/// A `multipart/form-data` body with one `file` part holding `data`, named `name`.
/// Refused when the data contains the boundary, since the body would then be cut short.
pub(super) fn multipart_file(name: &str, data: &[u8]) -> Result<Vec<u8>> {
    if contains_bytes(data, FILE_BOUNDARY.as_bytes()) {
        return Err(BackendError::Config(
            "the file contains the multipart boundary and cannot be uploaded".into(),
        ));
    }
    let delimiter = format!("--{FILE_BOUNDARY}");
    let head = format!(
        "{delimiter}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{}\"\r\n\
         Content-Type: application/octet-stream\r\n\r\n",
        quoted_filename(name)
    );
    let mut body = Vec::with_capacity(head.len() + data.len() + delimiter.len() + 8);
    body.extend_from_slice(head.as_bytes());
    body.extend_from_slice(data);
    body.extend_from_slice(format!("\r\n{delimiter}--\r\n").as_bytes());
    Ok(body)
}

/// A file name safe inside a quoted `filename="..."`: control characters dropped,
/// quotes and backslashes escaped.
pub(super) fn quoted_filename(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}

pub(super) fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

/// The body of a successful response as bytes. A failure maps to `BackendError::Status`,
/// as `read_json` does.
pub(super) async fn read_bytes(response: reqwest::Response) -> Result<Vec<u8>> {
    let status = response.status();
    let body = response.bytes().await?;
    if !status.is_success() {
        return Err(BackendError::Status {
            status: status.as_u16(),
            message: status_message(status.as_u16(), &body),
        });
    }
    Ok(body.to_vec())
}

/// Headers for every request: the `Anytype-Version` header only.
pub(crate) fn version_headers(api_version: &str) -> Result<HeaderMap> {
    let version = HeaderValue::from_str(api_version)
        .map_err(|_| BackendError::Config("api_version is not a valid header value".into()))?;
    let mut headers = HeaderMap::new();
    headers.insert(VERSION_HEADER, version);
    Ok(headers)
}

/// Headers for authenticated requests: the bearer key plus the version header.
pub(super) fn default_headers(api_version: &str, key: &ApiKey) -> Result<HeaderMap> {
    let mut authorization = HeaderValue::from_str(&format!("Bearer {}", key.expose_secret()))
        .map_err(|_| {
            BackendError::Config("API key contains characters not allowed in a header".into())
        })?;
    authorization.set_sensitive(true);

    let mut headers = version_headers(api_version)?;
    headers.insert(AUTHORIZATION, authorization);
    Ok(headers)
}

pub(crate) fn build_client(headers: HeaderMap) -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .default_headers(headers)
        .timeout(TIMEOUT)
        .build()?)
}

/// Turns a non-2xx response into `BackendError::Status`, otherwise decodes the body.
/// The server's own `message` (e.g. "failed to create a new challenge") is kept
/// so the user can see why a request failed.
pub(crate) async fn read_json<T: DeserializeOwned>(response: reqwest::Response) -> Result<T> {
    let status = response.status();
    let body = response.bytes().await?;
    if !status.is_success() {
        return Err(BackendError::Status {
            status: status.as_u16(),
            message: status_message(status.as_u16(), &body),
        });
    }
    Ok(serde_json::from_slice(&body)?)
}

/// `describe_status` plus the server's `message` field, when the body has one.
/// The body is never echoed in full, so a stray secret cannot leak through it.
pub(super) fn status_message(status: u16, body: &[u8]) -> String {
    let base = describe_status(status);
    let server = serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|value| value.get("message")?.as_str().map(str::to_owned));
    match server {
        Some(text) => format!("{base} ({})", truncate(&text, 160)),
        None => base.to_owned(),
    }
}

pub(super) fn truncate(text: &str, max_chars: usize) -> String {
    text.chars().take(max_chars).collect()
}

/// Trims a trailing slash and requires an http(s) scheme.
pub fn normalise_base_url(raw: &str) -> Result<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        Ok(trimmed.to_owned())
    } else {
        Err(BackendError::Config(format!(
            "backend url must start with http:// or https://, got {raw:?}"
        )))
    }
}

/// Appends `offset` and `limit`, using `&` when the path already has a query.
pub fn paged_path(path: &str, offset: usize, limit: usize) -> String {
    let separator = if path.contains('?') { '&' } else { '?' };
    format!("{path}{separator}offset={offset}&limit={limit}")
}

/// `Some` for a non-empty string, `None` for an empty one.
pub(super) fn non_empty(text: String) -> Option<String> {
    (!text.is_empty()).then_some(text)
}
