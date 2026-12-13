//! The one network call this feature needs: `POST /upload/image`.
//!
//! Kept beside the pure rules in [`crate::input`] so the regression test can
//! run against a local fixture without Tauri, and so the Tauri command stays a
//! thin adapter that reads the file, uploads, injects, submits.

use std::time::Duration;

use url::Url;

use crate::input::{uploaded_image, UploadedImage, UPLOAD_FIELD};
use crate::protocol;

/// How long the upload may take before the request is abandoned.
const UPLOAD_TIMEOUT: Duration = Duration::from_secs(60);
/// How long the submit may take.
const SUBMIT_TIMEOUT: Duration = Duration::from_secs(15);

/// Upload one image and return the name ComfyUI stored it under.
///
/// `file_name` is what ComfyUI records in `input/`; the caller supplies a
/// collision-resistant name so two sends of different images cannot overwrite
/// each other. The bytes are sent as-is: no re-encoding, no metadata rewriting.
pub fn upload_image(
    endpoint: &Url,
    file_name: &str,
    content_type: &str,
    bytes: &[u8],
) -> Result<UploadedImage, String> {
    if bytes.is_empty() {
        return Err("The image is empty, so there is nothing to send to ComfyUI".into());
    }
    if bytes.len() as u64 > crate::input::MAX_UPLOAD_BYTES {
        return Err(format!(
            "This image is larger than the {} MiB ComfyUI upload limit",
            crate::input::MAX_UPLOAD_BYTES / 1024 / 1024
        ));
    }
    let target = protocol::route(endpoint, "upload/image");
    let boundary = format!("----OmeraBoundary{}", uuid::Uuid::new_v4().simple());
    let body = multipart_body(&boundary, file_name, content_type, bytes);
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(UPLOAD_TIMEOUT)
        .timeout_write(UPLOAD_TIMEOUT)
        .build();
    let response = agent
        .post(target.as_str())
        .set(
            "Content-Type",
            &format!("multipart/form-data; boundary={boundary}"),
        )
        .send_bytes(&body)
        .map_err(|error| format!("Could not upload to ComfyUI at {endpoint}: {error}"))?;
    let mut text = String::new();
    use std::io::Read;
    response
        .into_reader()
        // The answer is a few dozen bytes; anything larger is not ours.
        .take(64 * 1024)
        .read_to_string(&mut text)
        .map_err(|error| format!("ComfyUI did not answer the upload: {error}"))?;
    uploaded_image(&text)
}

/// Submit an already-injected graph and return ComfyUI's answer.
pub fn submit(endpoint: &Url, payload: &serde_json::Value) -> Result<serde_json::Value, String> {
    let target = protocol::route(endpoint, "prompt");
    let body = serde_json::to_string(payload)
        .map_err(|error| format!("Could not serialize the workflow: {error}"))?;
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(SUBMIT_TIMEOUT)
        .build();
    // A rejected workflow is a normal answer with a JSON explanation, so read
    // the 4xx body rather than treating it as a transport failure.
    let response = match agent
        .post(target.as_str())
        .set("Content-Type", "application/json")
        .send_string(&body)
    {
        Ok(response) => response,
        Err(ureq::Error::Status(_, response)) => response,
        Err(error) => {
            return Err(format!("Could not reach ComfyUI at {endpoint}: {error}"));
        }
    };
    let mut text = String::new();
    use std::io::Read;
    response
        .into_reader()
        .take(1024 * 1024)
        .read_to_string(&mut text)
        .map_err(|error| format!("ComfyUI did not answer the submission: {error}"))?;
    serde_json::from_str(&text)
        .map_err(|_| "ComfyUI rejected the workflow but did not explain why".to_string())
}

fn multipart_body(boundary: &str, file_name: &str, content_type: &str, bytes: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(bytes.len() + 512);
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(
        format!(
            "Content-Disposition: form-data; name=\"{UPLOAD_FIELD}\"; filename=\"{}\"\r\n",
            escape(file_name)
        )
        .as_bytes(),
    );
    body.extend_from_slice(format!("Content-Type: {content_type}\r\n\r\n").as_bytes());
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{boundary}\r\n").as_bytes());
    // ComfyUI stores the upload under `input/` by default; being explicit means
    // an intervening proxy cannot redirect it into another folder.
    body.extend_from_slice(b"Content-Disposition: form-data; name=\"type\"\r\n\r\ninput\r\n");
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    body
}

/// Quote a file name for a multipart header without letting it end the header.
fn escape(value: &str) -> String {
    value
        .chars()
        .filter(|character| !character.is_control())
        .map(|character| match character {
            '"' => '_',
            '\\' => '_',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_multipart_body_is_framed_and_the_name_cannot_end_a_header() {
        let body = multipart_body("B", "a\"b\r\nX: y.png", "image/png", b"PNG");
        let text = String::from_utf8_lossy(&body);
        assert!(text.starts_with("--B\r\n"));
        assert!(text.contains("name=\"image\"; filename=\"a_bX: y.png\""));
        assert!(!text.contains("a\"b"));
        assert!(text.contains("name=\"type\"\r\n\r\ninput\r\n"));
        assert!(text.ends_with("--B--\r\n"));
        assert!(body.windows(3).any(|window| window == b"PNG"));
    }

    #[test]
    fn an_empty_or_oversized_image_is_refused_before_any_request() {
        let endpoint = Url::parse("http://127.0.0.1:8188").unwrap();
        assert!(upload_image(&endpoint, "x.png", "image/png", b"").is_err());
        let huge = vec![0u8; (crate::input::MAX_UPLOAD_BYTES + 1) as usize];
        let error = upload_image(&endpoint, "x.png", "image/png", &huge).unwrap_err();
        assert!(error.contains("64 MiB"), "{error}");
    }
}
