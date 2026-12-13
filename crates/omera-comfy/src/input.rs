//! Sending a library image to ComfyUI as a workflow input.
//!
//! ComfyUI accepts an upload at `POST /upload/image` (multipart, field `image`)
//! and answers with the name it stored under its `input/` directory. A
//! `LoadImage` node then refers to that name. Nothing else is needed: the image
//! bytes never enter the workflow JSON.
//!
//! This module holds everything that can be decided without a socket — which
//! nodes can receive an image, what the injected widget value looks like, and
//! how the upload answer is read — so the rules are testable offline and the
//! Tauri command stays a thin adapter.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

/// Nodes that load an image from ComfyUI's input directory.
const LOAD_IMAGE: &[&str] = &["LoadImage"];
/// Nodes that use an image as a control or style reference.
const REFERENCE_IMAGE: &[&str] = &[
    "LoadImageMask",
    "ControlNetLoader",
    "LoadImageFromPath",
    "ImageOnlyCheckpointLoader",
    "ETN_LoadImageBase64",
];
/// ControlNet apply/preprocessor nodes read the image through a loader; the
/// widget they expose is the image name, so they are offered too.
const CONTROLNET_APPLY: &[&str] = &[
    "ControlNetApply",
    "ControlNetApplyAdvanced",
    "ControlNetApplySD3",
    "ACN_AdvancedControlNetApply",
    "SetUnionControlNetType",
];

/// The largest image ComfyUI is asked to accept, matching the capture limit.
pub const MAX_UPLOAD_BYTES: u64 = 64 * 1024 * 1024;

/// A node that can take an uploaded image.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageNode {
    /// Node id as it appears in the graph (`"12"`).
    pub id: String,
    /// `class_type`.
    pub class_type: String,
    /// The widget the image name is written to.
    pub input_key: String,
    /// `load` for a `LoadImage`, `reference` for a ControlNet or similar.
    pub role: &'static str,
    /// Current widget value, for the dialog.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<String>,
}

/// Why a graph has no usable image node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InjectionError {
    /// The graph is not a node map, or holds no nodes at all.
    NotAGraph(&'static str),
    /// Nothing in the graph can receive an image.
    NoImageNode,
    /// The chosen node is not in the graph any more.
    NodeMissing(String),
    /// The chosen node does not take an image name.
    NodeNotAnImageNode(String),
}

impl InjectionError {
    /// Message shown in the UI; it names what the user can do about it.
    pub fn message(&self) -> String {
        match self {
            Self::NotAGraph(reason) => format!("This workflow cannot be used: {reason}"),
            Self::NoImageNode => "This workflow has no LoadImage or ControlNet node, so there is \
                 nowhere to put the reference image. Add one in ComfyUI, then send again."
                .to_string(),
            Self::NodeMissing(id) => {
                format!("Node {id} is no longer in this workflow. Choose a node again.")
            }
            Self::NodeNotAnImageNode(id) => {
                format!("Node {id} does not take an image. Choose a LoadImage or ControlNet node.")
            }
        }
    }
}

/// Whether this class type can receive an image name, and in which role.
fn classify(class_type: &str) -> Option<(&'static str, &'static str)> {
    // A node's class is matched exactly first; the graph may also carry the
    // newer `comfyui` namespaced form such as `comfyui/…
    let bare = class_type.trim();
    if LOAD_IMAGE.contains(&bare) {
        return Some(("image", "load"));
    }
    if REFERENCE_IMAGE.contains(&bare) {
        return Some(("image", "reference"));
    }
    if CONTROLNET_APPLY.contains(&bare) {
        return Some(("image", "reference"));
    }
    None
}

/// The node map of a workflow.
///
/// The app stores either the API graph (`{"3": {"class_type": …}}`) or the UI
/// export (`{"nodes": [...], "links": [...]}`), and `submission_payload`
/// already unwraps the latter. This mirrors that shape so the dialog and the
/// injection agree about what the graph is.
pub fn api_graph(graph: &Value) -> Result<&Map<String, Value>, InjectionError> {
    let root = graph
        .as_object()
        .ok_or(InjectionError::NotAGraph("it is not a JSON object"))?;
    if let Some(prompt) = root.get("prompt").and_then(Value::as_object) {
        return Ok(prompt);
    }
    Ok(root)
}

/// Every node in the graph that can receive an uploaded image, in graph order.
pub fn image_nodes(graph: &Value) -> Result<Vec<ImageNode>, InjectionError> {
    let nodes = api_graph(graph)?;
    let mut found = Vec::new();
    for (id, node) in nodes {
        let Some(class_type) = node.get("class_type").and_then(Value::as_str) else {
            continue;
        };
        let Some((input_key, role)) = classify(class_type) else {
            continue;
        };
        let current = node
            .get("inputs")
            .and_then(|inputs| inputs.get(input_key))
            .and_then(Value::as_str)
            .map(str::to_string);
        found.push(ImageNode {
            id: id.clone(),
            class_type: class_type.to_string(),
            input_key: input_key.to_string(),
            role,
            current,
        });
    }
    if found.is_empty() {
        return Err(InjectionError::NoImageNode);
    }
    Ok(found)
}

/// Replacement for the widget value in the graph.
///
/// ComfyUI accepts either the bare filename or `subfolder/name` for an image
/// stored under `input/`. The upload answer is normalised here so the value in
/// the workflow is exactly what `LoadImage` expects.
pub fn widget_value(uploaded: &UploadedImage) -> String {
    match uploaded.subfolder.as_deref() {
        Some(subfolder) if !subfolder.is_empty() => format!("{subfolder}/{}", uploaded.name),
        _ => uploaded.name.clone(),
    }
}

/// Put `value` into the named node's input, returning the graph that is sent.
///
/// The graph passed in is not modified: the caller keeps the original for the
/// library, and only the submission carries the reference image.
pub fn inject(graph: &Value, node_id: &str, value: &str) -> Result<Value, InjectionError> {
    let _ = api_graph(graph)?;
    // Reject a node that no longer exists, or one that cannot take an image,
    // rather than adding an input the node will ignore.
    let nodes = image_nodes(graph)?;
    let node = nodes
        .iter()
        .find(|node| node.id == node_id)
        .ok_or_else(|| {
            if api_graph(graph)
                .map(|map| map.contains_key(node_id))
                .unwrap_or(false)
            {
                InjectionError::NodeNotAnImageNode(node_id.to_string())
            } else {
                InjectionError::NodeMissing(node_id.to_string())
            }
        })?;
    let input_key = node.input_key.clone();

    let mut copy = graph.clone();
    let root = copy
        .as_object_mut()
        .ok_or(InjectionError::NotAGraph("it is not a JSON object"))?;
    // The node lives either at the root or under `prompt`; write back where the
    // lookup found it so a wrapped graph stays wrapped.
    let map = match root.get_mut("prompt").and_then(Value::as_object_mut) {
        Some(prompt) if prompt.contains_key(node_id) => prompt,
        _ => root,
    };
    let node = map
        .get_mut(node_id)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| InjectionError::NodeMissing(node_id.to_string()))?;
    let inputs = node
        .entry("inputs")
        .or_insert_with(|| Value::Object(Map::new()));
    if !inputs.is_object() {
        *inputs = Value::Object(Map::new());
    }
    inputs
        .as_object_mut()
        .expect("inputs is an object")
        .insert(input_key.to_string(), json!(value));
    Ok(copy)
}

/// The name ComfyUI stored the upload under.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadedImage {
    /// File name inside `input/`.
    pub name: String,
    /// Subfolder inside `input/`, when ComfyUI reports one.
    #[serde(default)]
    pub subfolder: Option<String>,
    /// Content type ComfyUI reported, when it reports one.
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
}

/// Read `/upload/image`'s answer.
///
/// ComfyUI answers `{"name": "…", "subfolder": "", "type": "input"}`; some
/// versions answer with a plain string. Both are accepted, and the name is
/// constrained so a hostile or confused server cannot point the workflow at a
/// path outside `input/`.
pub fn uploaded_image(body: &str) -> Result<UploadedImage, String> {
    let trimmed = body.trim();
    let parsed: Value = if trimmed.starts_with('{') {
        serde_json::from_str(trimmed).map_err(|_| "ComfyUI returned an unreadable upload answer")?
    } else {
        // A bare quoted or unquoted file name.
        let name = trimmed.trim_matches('"');
        json!({ "name": name })
    };
    let name = parsed
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .ok_or("ComfyUI's upload answer did not name the stored image")?;
    // A name is a file name, not a path: no separators, no traversal, no
    // control characters, and no leading dot.
    if name.len() > 255
        || name.contains(['/', '\\'])
        || name.contains("..")
        || name.starts_with('.')
        || name.chars().any(char::is_control)
    {
        return Err("ComfyUI returned an image name that is not a plain file name".to_string());
    }
    let subfolder = parsed
        .get("subfolder")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|sub| !sub.is_empty())
        .map(str::to_string);
    if let Some(subfolder) = &subfolder {
        if subfolder.len() > 255
            || subfolder.starts_with('/')
            || subfolder.contains("..")
            || subfolder.contains('\\')
            || subfolder.chars().any(char::is_control)
        {
            return Err("ComfyUI returned an upload subfolder outside its input directory".into());
        }
    }
    Ok(UploadedImage {
        name: name.to_string(),
        subfolder,
        kind: parsed
            .get("type")
            .and_then(Value::as_str)
            .map(str::to_string),
    })
}

/// The multipart field name ComfyUI's `/upload/image` reads.
pub const UPLOAD_FIELD: &str = "image";

#[cfg(test)]
mod tests {
    use super::*;

    fn graph() -> Value {
        json!({
            "3": {"class_type": "KSampler", "inputs": {"seed": 1}},
            "10": {"class_type": "LoadImage", "inputs": {"image": "old.png", "upload": "image"}},
            "11": {"class_type": "ControlNetApplyAdvanced", "inputs": {"image": ["10", 0]}},
            "12": {"class_type": "PreviewImage", "inputs": {}}
        })
    }

    #[test]
    fn image_nodes_are_listed_with_their_role_and_current_value() {
        let nodes = image_nodes(&graph()).unwrap();
        assert_eq!(
            nodes,
            vec![
                ImageNode {
                    id: "10".into(),
                    class_type: "LoadImage".into(),
                    input_key: "image".into(),
                    role: "load",
                    current: Some("old.png".into()),
                },
                ImageNode {
                    id: "11".into(),
                    class_type: "ControlNetApplyAdvanced".into(),
                    input_key: "image".into(),
                    role: "reference",
                    current: None,
                },
            ]
        );
    }

    #[test]
    fn a_graph_without_an_image_node_says_so() {
        let plain = json!({"1": {"class_type": "KSampler", "inputs": {}}});
        assert_eq!(image_nodes(&plain), Err(InjectionError::NoImageNode));
        assert!(InjectionError::NoImageNode
            .message()
            .contains("LoadImage or ControlNet"));
        assert_eq!(
            image_nodes(&json!([1, 2])),
            Err(InjectionError::NotAGraph("it is not a JSON object"))
        );
    }

    #[test]
    fn injection_writes_only_the_chosen_node_and_leaves_the_original_alone() {
        let original = graph();
        let value = widget_value(&UploadedImage {
            name: "reference.png".into(),
            subfolder: None,
            kind: Some("input".into()),
        });
        let injected = inject(&original, "10", &value).unwrap();
        assert_eq!(injected["10"]["inputs"]["image"], "reference.png");
        // Everything else is untouched, and the source graph still has its
        // original value: the library file is the reference, never rewritten.
        assert_eq!(injected["10"]["inputs"]["upload"], "image");
        assert_eq!(injected["3"], original["3"]);
        assert_eq!(original["10"]["inputs"]["image"], "old.png");
    }

    #[test]
    fn the_controlnet_node_gets_the_same_widget() {
        let injected = inject(&graph(), "11", "style.png").unwrap();
        assert_eq!(injected["11"]["inputs"]["image"], "style.png");
    }

    #[test]
    fn a_missing_or_wrong_node_is_named_in_the_error() {
        assert_eq!(
            inject(&graph(), "99", "x.png"),
            Err(InjectionError::NodeMissing("99".into()))
        );
        assert_eq!(
            inject(&graph(), "12", "x.png"),
            Err(InjectionError::NodeNotAnImageNode("12".into()))
        );
        assert!(InjectionError::NodeNotAnImageNode("12".into())
            .message()
            .contains("LoadImage"));
    }

    #[test]
    fn a_wrapped_graph_is_injected_in_place_and_stays_wrapped() {
        let wrapped = json!({"prompt": graph(), "client_id": "abc"});
        let injected = inject(&wrapped, "10", "ref.png").unwrap();
        assert_eq!(injected["prompt"]["10"]["inputs"]["image"], "ref.png");
        assert_eq!(injected["client_id"], "abc");
        assert_eq!(injected["prompt"]["10"]["inputs"]["upload"], "image");
    }

    #[test]
    fn the_upload_answer_is_read_and_constrained() {
        let answer = uploaded_image(r#"{"name":"ref.png","subfolder":"","type":"input"}"#).unwrap();
        assert_eq!(answer.name, "ref.png");
        assert_eq!(widget_value(&answer), "ref.png");
        assert_eq!(answer.kind.as_deref(), Some("input"));

        let nested = uploaded_image(r#"{"name":"ref.png","subfolder":"batch"}"#).unwrap();
        assert_eq!(widget_value(&nested), "batch/ref.png");
        assert_eq!(uploaded_image(r#""bare.png""#).unwrap().name, "bare.png");

        for hostile in [
            r#"{"name":"../escape.png"}"#,
            r#"{"name":"/etc/passwd"}"#,
            r#"{"name":"a\\b.png"}"#,
            r#"{"name":""}"#,
            r#"{"name":".hidden"}"#,
            r#"{"subfolder":"../up","name":"x.png"}"#,
            r#"{}"#,
        ] {
            assert!(uploaded_image(hostile).is_err(), "{hostile}");
        }
    }

    #[test]
    fn the_bare_answer_is_also_accepted_as_a_name() {
        assert_eq!(uploaded_image("plain.png").unwrap().name, "plain.png");
    }
}
