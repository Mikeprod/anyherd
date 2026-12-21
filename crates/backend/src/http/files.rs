use super::{multipart_file, read_bytes, read_json, Access, HttpBackend, FILE_BOUNDARY};

use crate::error::{BackendError, Result};
use anyterm_core::{ObjectId, SpaceId};
use serde_json::Value;
impl HttpBackend {
    /// `GET .../files/{id}/content`. The file object's id is the file id here, as the
    /// live file test confirmed (`crates/move/tests/live_kinds.rs`).
    pub(super) async fn download_file(&self, space: &SpaceId, id: &ObjectId) -> Result<Vec<u8>> {
        let path = format!("/v2/spaces/{space}/files/{id}/content");
        tracing::debug!(path, "GET");
        let response = self
            .send(Access::Read, || self.client.get(self.url(&path)))
            .await?;
        read_bytes(response).await
    }

    /// `POST .../files` with the bytes as the `file` part. The reqwest build has no
    /// multipart feature, so the body is written by `multipart_file`.
    pub(super) async fn upload_file(
        &self,
        space: &SpaceId,
        name: &str,
        data: &[u8],
    ) -> Result<ObjectId> {
        let body = multipart_file(name, data)?;
        let content_type = format!("multipart/form-data; boundary={FILE_BOUNDARY}");
        let path = format!("/v2/spaces/{space}/files");
        tracing::debug!(path, "POST");
        let response = self
            .send(Access::Write, || {
                self.client
                    .post(self.url(&path))
                    .header(reqwest::header::CONTENT_TYPE, content_type.clone())
                    .body(body.clone())
            })
            .await?;
        let created: Value = read_json(response).await?;
        created
            .get("id")
            .and_then(Value::as_str)
            .map(ObjectId::new)
            .ok_or_else(|| BackendError::Config("the upload response has no file id".into()))
    }
}
