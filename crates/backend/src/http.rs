use std::collections::BTreeSet;

use anyherd_core::{ObjectId, ObjectSummary, SpaceId};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use crate::auth::ApiKey;
use crate::dto::{ListResponse, ObjectRow, TemplateRow};
use crate::error::Result;
mod access;
mod catalog;
mod collections;
mod files;
mod pacing;
mod reads;
mod writes;

mod backend;
#[cfg(test)]
mod tests;
mod transport;

pub(crate) use transport::build_client;
pub use transport::normalise_base_url;
pub use transport::paged_path;
pub(crate) use transport::read_json;
pub(crate) use transport::version_headers;
use transport::{
    default_headers, multipart_file, non_empty, read_bytes, FILE_BOUNDARY, PAGE_SIZE,
    UNLISTED_TYPES,
};

use pacing::{retry_after_seconds, Pacer, RetryPolicy};

/// Whether a request changes the space. Only a write takes a turn from the pacer; a read
/// (including a search, which is a POST) is sent at once. Both are retried on a 429.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Access {
    Read,
    Write,
}

/// Client for the local Anytype API (`docs/API-NOTES.md`).
/// Every request carries the bearer key and the `Anytype-Version` header, and goes
/// through `send`. Writes are spaced out by the pacer; every request is retried on a 429.
pub struct HttpBackend {
    client: reqwest::Client,
    base_url: String,
    pacer: Pacer,
    policy: RetryPolicy,
}

impl HttpBackend {
    pub fn new(base_url: &str, api_version: &str, key: &ApiKey) -> Result<Self> {
        Self::with_policy(base_url, api_version, key, RetryPolicy::default())
    }

    pub(crate) fn with_policy(
        base_url: &str,
        api_version: &str,
        key: &ApiKey,
        policy: RetryPolicy,
    ) -> Result<Self> {
        let base_url = normalise_base_url(base_url)?;
        let client = build_client(default_headers(api_version, key)?)?;
        Ok(Self {
            client,
            base_url,
            pacer: Pacer::new(policy.burst, policy.per_second),
            policy,
        })
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    /// Sends one request. A write first takes its turn from the pacer. A 429 is sent again
    /// after a wait that grows each time, up to `max_attempts` sends in all (each send of a
    /// write takes its own turn). The last reply is returned either way, and `read_json` or
    /// `read_bytes` reports it.
    pub(super) async fn send(
        &self,
        access: Access,
        build: impl Fn() -> reqwest::RequestBuilder,
    ) -> Result<reqwest::Response> {
        let mut retry = 0;
        loop {
            if access == Access::Write {
                self.pacer.turn().await;
            }
            let response = build().send().await?;
            let limited = response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS;
            if !limited || retry + 1 >= self.policy.max_attempts {
                return Ok(response);
            }
            retry += 1;
            let retry_after =
                retry_after_seconds(response.headers().get(reqwest::header::RETRY_AFTER));
            let wait = self.policy.wait_before(retry, retry_after);
            tracing::warn!(
                retry,
                wait_ms = u64::try_from(wait.as_millis()).unwrap_or(u64::MAX),
                "rate limited, retrying"
            );
            tokio::time::sleep(wait).await;
        }
    }

    async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let url = self.url(path);
        tracing::debug!(path, "GET");
        let response = self.send(Access::Read, || self.client.get(&url)).await?;
        read_json(response).await
    }

    async fn get_json_list<R: DeserializeOwned>(&self, path: &str) -> Result<Vec<R>> {
        self.paged_all(path, None).await
    }

    async fn post_json<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T> {
        self.post_as(Access::Write, path, body).await
    }

    /// A search: a POST whose body is a query. It reads, so it is not paced.
    async fn search_json<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T> {
        self.post_as(Access::Read, path, body).await
    }

    async fn post_as<T: DeserializeOwned>(
        &self,
        access: Access,
        path: &str,
        body: &Value,
    ) -> Result<T> {
        tracing::debug!(path, "POST");
        let response = self
            .send(access, || self.client.post(self.url(path)).json(body))
            .await?;
        read_json(response).await
    }

    async fn patch_json<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T> {
        tracing::debug!(path, "PATCH");
        let response = self
            .send(Access::Write, || {
                self.client.patch(self.url(path)).json(body)
            })
            .await?;
        read_json(response).await
    }

    /// Follows `has_more` until the collection is exhausted. Uses a search with
    /// `body` when given (the search endpoints), otherwise GET.
    async fn paged_all<R: DeserializeOwned>(
        &self,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Vec<R>> {
        let mut rows = Vec::new();
        let mut offset = 0;
        loop {
            let page_path = paged_path(path, offset, PAGE_SIZE);
            let page: ListResponse<R> = match body {
                Some(body) => self.search_json(&page_path, body).await?,
                None => self.get_json(&page_path).await?,
            };
            let received = page.data.len();
            rows.extend(page.data);
            if !page.has_more || received == 0 {
                return Ok(rows);
            }
            offset += received;
        }
    }
}

/// The offset of the next page after one that started at `offset` and held
/// `received` rows, or `None` when the list is complete. An empty page with
/// `has_more` also ends the list, so a server that says so cannot loop forever.
pub(super) fn next_offset(offset: usize, received: usize, has_more: bool) -> Option<usize> {
    (has_more && received > 0).then_some(offset + received)
}

/// A template row as an object of type `template`; the name is the template's own name.
fn template_summary(space: &SpaceId, row: TemplateRow) -> ObjectSummary {
    ObjectSummary {
        id: ObjectId::new(row.id),
        space: space.clone(),
        name: row.name,
        type_key: "template".into(),
        template_for: non_empty(row.template_for),
        template_default: row.default,
    }
}

impl HttpBackend {
    /// One page of a list, starting at `offset`, with the same body rule as `paged_all`.
    pub(super) async fn one_page<R: DeserializeOwned>(
        &self,
        path: &str,
        body: Option<&Value>,
        offset: usize,
    ) -> Result<ListResponse<R>> {
        let page_path = paged_path(path, offset, PAGE_SIZE);
        match body {
            Some(body) => self.search_json(&page_path, body).await,
            None => self.get_json(&page_path).await,
        }
    }

    /// The space's templates, read from the templates endpoint. Their type is
    /// `template`; the name is the template's own name.
    async fn templates(&self, space: &SpaceId) -> Result<Vec<ObjectSummary>> {
        let rows: Vec<TemplateRow> = self
            .paged_all(&format!("/v2/spaces/{space}/templates"), None)
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| template_summary(space, row))
            .collect())
    }

    /// Adds the files, collections and queries that the object list leaves out, each
    /// found by a search on its type key. An object already listed is not added again.
    async fn add_unlisted(&self, space: &SpaceId, rows: &mut Vec<ObjectRow>) -> Result<()> {
        let mut seen: BTreeSet<String> = rows.iter().map(|row| row.id.clone()).collect();
        for key in UNLISTED_TYPES {
            let body = json!({ "query": "", "type": key });
            let found: Vec<ObjectRow> = self
                .paged_all(&format!("/v2/spaces/{space}/search"), Some(&body))
                .await?;
            rows.extend(found.into_iter().filter(|row| seen.insert(row.id.clone())));
        }
        Ok(())
    }
}
