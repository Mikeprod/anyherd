//! First-run pairing with the Anytype desktop app (`docs/API-NOTES.md`,
//! "Authentication (v2)"). Both endpoints are unauthenticated: the user proves
//! who they are by reading the 4-digit code from the desktop app.

use serde::{Deserialize, Serialize};

use crate::auth::ApiKey;
use crate::error::Result;
use crate::http::{build_client, normalise_base_url, read_json, version_headers};

#[derive(Debug, Serialize)]
struct ChallengeRequest<'a> {
    app_name: &'a str,
}

#[derive(Debug, Deserialize)]
struct ChallengeResponse {
    challenge_id: String,
}

#[derive(Debug, Serialize)]
struct ApiKeyRequest<'a> {
    challenge_id: &'a str,
    code: &'a str,
}

#[derive(Debug, Deserialize)]
struct ApiKeyResponse {
    api_key: String,
    #[serde(default)]
    grant: Grant,
}

/// What the new key may do. Field names follow the spec's `ApiKeyGrant`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Grant {
    #[serde(default)]
    pub permission: String,
    #[serde(default)]
    pub all_spaces: bool,
}

#[derive(Debug)]
pub struct Paired {
    pub key: ApiKey,
    pub grant: Grant,
}

pub struct Pairing {
    client: reqwest::Client,
    base_url: String,
}

impl Pairing {
    /// Pairing runs before a key exists, so no bearer header is sent.
    pub fn new(base_url: &str, api_version: &str) -> Result<Self> {
        let base_url = normalise_base_url(base_url)?;
        let client = build_client(version_headers(api_version)?)?;
        Ok(Self { client, base_url })
    }

    /// Asks the desktop app to show a 4-digit code. Returns the challenge id.
    pub async fn start(&self, app_name: &str) -> Result<String> {
        let response = self
            .client
            .post(format!("{}/v2/auth/challenges", self.base_url))
            .json(&ChallengeRequest { app_name })
            .send()
            .await?;
        let body: ChallengeResponse = read_json(response).await?;
        Ok(body.challenge_id)
    }

    /// Exchanges the code the user typed for an API key.
    pub async fn finish(&self, challenge_id: &str, code: &str) -> Result<Paired> {
        let response = self
            .client
            .post(format!("{}/v2/auth/api_keys", self.base_url))
            .json(&ApiKeyRequest { challenge_id, code })
            .send()
            .await?;
        let body: ApiKeyResponse = read_json(response).await?;
        Ok(Paired {
            key: ApiKey::new(body.api_key)?,
            grant: body.grant,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_server::{bind, serve};

    #[tokio::test]
    async fn pairing_sends_challenge_then_code_without_bearer() {
        let (listener, base) = bind();
        let server = std::thread::spawn(move || {
            serve(
                listener,
                vec![
                    (201, r#"{"challenge_id":"c-1"}"#),
                    (
                        201,
                        r#"{"api_key":"anytype_abc_def","grant":{"permission":"readwrite","all_spaces":true}}"#,
                    ),
                ],
            )
        });

        let pairing = Pairing::new(&base, "2025-11-08").unwrap();
        assert_eq!(pairing.start("anyherd").await.unwrap(), "c-1");
        let paired = pairing.finish("c-1", "1234").await.unwrap();
        assert_eq!(paired.grant.permission, "readwrite");
        assert!(paired.grant.all_spaces);

        let requests = server.join().unwrap();
        assert!(requests[0].starts_with("POST /v2/auth/challenges HTTP/1.1"));
        assert!(requests[0].contains(r#"{"app_name":"anyherd"}"#));
        assert!(requests[1].starts_with("POST /v2/auth/api_keys HTTP/1.1"));
        assert!(requests[1].contains(r#""challenge_id":"c-1""#));
        assert!(requests[1].contains(r#""code":"1234""#));
        for request in &requests {
            let lower = request.to_ascii_lowercase();
            assert!(lower.contains("anytype-version: 2025-11-08"));
            assert!(
                !lower.contains("authorization:"),
                "pairing must not send a bearer key"
            );
        }
    }

    #[tokio::test]
    async fn rejected_code_is_reported_as_a_status_error() {
        let (listener, base) = bind();
        let server = std::thread::spawn(move || serve(listener, vec![(401, r#"{}"#)]));

        let pairing = Pairing::new(&base, "2025-11-08").unwrap();
        let error = pairing.finish("c-1", "0000").await.unwrap_err();
        assert!(matches!(
            error,
            crate::error::BackendError::Status { status: 401, .. }
        ));
        server.join().unwrap();
    }
}
