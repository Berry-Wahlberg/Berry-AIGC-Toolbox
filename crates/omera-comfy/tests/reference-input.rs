//! The upload and the injection, end to end against a local ComfyUI-shaped
//! fixture: a real multipart body, a real `/upload/image` answer, the graph the
//! `/prompt` route received, and the reference image's bytes and mtime.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

use omera_comfy::input::{image_nodes, inject, uploaded_image, widget_value};
use omera_comfy::protocol::endpoint;
use omera_comfy::upload::{submit, upload_image};
use serde_json::{json, Value};

const PNG: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R',
];

/// What the fixture received, so the test can assert on the wire format.
#[derive(Default)]
struct Received {
    upload_body: Vec<u8>,
    upload_headers: String,
    prompt_body: String,
}

struct Fixture {
    base: String,
    received: Arc<Mutex<Received>>,
}

impl Fixture {
    fn start(answer: &'static str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let received = Arc::new(Mutex::new(Received::default()));
        let sink = received.clone();
        thread::spawn(move || {
            for stream in listener.incoming().take(2) {
                let Ok(mut stream) = stream else { continue };
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    if stream.read(&mut byte).unwrap_or(0) == 0 {
                        break;
                    }
                    head.push(byte[0]);
                }
                let head = String::from_utf8_lossy(&head).into_owned();
                let length = head
                    .lines()
                    .find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse().ok())
                            .flatten()
                    })
                    .unwrap_or(0usize);
                let mut body = vec![0u8; length];
                let mut read = 0;
                while read < length {
                    match stream.read(&mut body[read..]) {
                        Ok(0) | Err(_) => break,
                        Ok(count) => read += count,
                    }
                }
                let (status, payload) = if head.starts_with("POST /upload/image ") {
                    sink.lock().unwrap().upload_headers = head.clone();
                    sink.lock().unwrap().upload_body = body;
                    ("200 OK", answer)
                } else {
                    sink.lock().unwrap().prompt_body = String::from_utf8_lossy(&body).into_owned();
                    ("200 OK", r#"{"prompt_id":"fixture-1","number":1}"#)
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                    payload.len()
                );
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.flush();
            }
        });
        Self { base, received }
    }
}

fn library_image() -> (tempfile::TempDir, std::path::PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("reference.png");
    std::fs::write(&path, PNG).unwrap();
    (temp, path)
}

fn graph() -> Value {
    json!({
        "3": {"class_type": "KSampler", "inputs": {"seed": 42}},
        "10": {"class_type": "LoadImage", "inputs": {"image": "original.png", "upload": "image"}},
        "11": {"class_type": "ControlNetApplyAdvanced", "inputs": {"strength": 0.8}}
    })
}

#[test]
fn a_library_image_is_uploaded_then_referenced_by_the_chosen_node() {
    let fixture = Fixture::start(r#"{"name":"omera-reference.png","subfolder":"","type":"input"}"#);
    let base = endpoint(&fixture.base).unwrap();
    let (temp, haystack) = library_image();
    let before = std::fs::metadata(&haystack).unwrap().modified().unwrap();
    let bytes = std::fs::read(&haystack).unwrap();

    let uploaded = upload_image(&base, "omera-reference.png", "image/png", &bytes).unwrap();
    assert_eq!(uploaded.name, "omera-reference.png");
    let value = widget_value(&uploaded);

    // The graph offers both nodes, and the user picked the ControlNet one.
    let nodes = image_nodes(&graph()).unwrap();
    assert_eq!(
        nodes.iter().map(|node| node.role).collect::<Vec<_>>(),
        vec!["load", "reference"]
    );
    let payload = inject(&graph(), "11", &value).unwrap();
    let answer = submit(&base, &payload).unwrap();
    assert_eq!(answer["prompt_id"], "fixture-1");

    let received = fixture.received.lock().unwrap();
    // The upload was real multipart with the field ComfyUI reads.
    let headers = received.upload_headers.to_ascii_lowercase();
    assert!(
        headers.contains("multipart/form-data; boundary="),
        "{headers}"
    );
    let body = String::from_utf8_lossy(&received.upload_body);
    assert!(body.contains("name=\"image\"; filename=\"omera-reference.png\""));
    assert!(body.contains("name=\"type\"\r\n\r\ninput"));
    assert!(received
        .upload_body
        .windows(4)
        .any(|window| window == &PNG[..4]));

    // The prompt references the uploaded name and not the library path, and
    // the image bytes never travel inside the workflow JSON.
    let submitted: Value = serde_json::from_str(&received.prompt_body).unwrap();
    assert_eq!(submitted["11"]["inputs"]["image"], "omera-reference.png");
    assert_eq!(submitted["10"]["inputs"]["image"], "original.png");
    assert!(!received.prompt_body.contains(temp.path().to_str().unwrap()));

    // The reference image is read-only: same bytes, same mtime.
    assert_eq!(std::fs::read(&haystack).unwrap(), PNG);
    assert_eq!(
        std::fs::metadata(&haystack).unwrap().modified().unwrap(),
        before
    );
}

#[test]
fn a_graph_without_an_image_node_stops_before_uploading() {
    let fixture = Fixture::start(r#"{"name":"unused.png"}"#);
    let plain = json!({"1": {"class_type": "KSampler", "inputs": {}}});
    let error = image_nodes(&plain).unwrap_err();
    assert!(error
        .message()
        .contains("nowhere to put the reference image"));
    // Nothing was sent, so the fixture saw no request at all.
    assert!(fixture.received.lock().unwrap().upload_body.is_empty());
}

#[test]
fn an_unreachable_endpoint_names_the_endpoint_and_keeps_the_library_untouched() {
    // Bind and drop to get a port nothing is listening on.
    let port = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };
    let base = endpoint(&format!("http://127.0.0.1:{port}")).unwrap();
    let (_temp, haystack) = library_image();
    let before = std::fs::metadata(&haystack).unwrap().modified().unwrap();
    let bytes = std::fs::read(&haystack).unwrap();
    let error = upload_image(&base, "reference.png", "image/png", &bytes).unwrap_err();
    assert!(error.contains(&port.to_string()), "{error}");
    assert_eq!(std::fs::read(&haystack).unwrap(), PNG);
    assert_eq!(
        std::fs::metadata(&haystack).unwrap().modified().unwrap(),
        before
    );
}

#[test]
fn a_hostile_upload_answer_never_becomes_a_workflow_value() {
    for answer in [
        r#"{"name":"../../etc/passwd"}"#,
        r#"{"name":"/absolute.png"}"#,
        r#"{"name":"a\\b.png"}"#,
    ] {
        assert!(uploaded_image(answer).is_err(), "{answer}");
    }
}
