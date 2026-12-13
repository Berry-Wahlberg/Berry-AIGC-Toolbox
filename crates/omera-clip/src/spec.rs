//! Per-model configuration for the embedding engine.
//!
//! CLIP, SigLIP and SigLIP 2 do not share preprocessing constants, text length
//! or ONNX input names. Everything that varies is read from the model
//! directory's config files and carried in an [`EmbeddingModelSpec`], so adding
//! a family does not add branches to the inference code.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Which family a model directory belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelArchitecture {
    /// Original CLIP: CLIP mean/std normalization, 77-token text, two towers.
    Clip,
    /// SigLIP / SigLIP 2: 0.5 mean/std, model-configured text length, lower-cased
    /// input. Exports may be split towers or one combined graph.
    Siglip,
}

/// How the ONNX files in a directory are laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GraphLayout {
    /// Separate vision and text graphs; projections may be absent.
    Split,
    /// One graph taking both inputs and emitting projected embeddings.
    Combined,
}

/// Image preprocessing constants, in the order ONNX expects them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImagePreprocess {
    pub image_size: u32,
    pub mean: [f32; 3],
    pub std: [f32; 3],
}

/// Everything that varies between embedding model families.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmbeddingModelSpec {
    pub architecture: ModelArchitecture,
    pub layout: GraphLayout,
    pub preprocess: ImagePreprocess,
    /// Text tokens including start/end markers; `Some` only for combined graphs
    /// that embed text themselves.
    pub text_max_length: usize,
    /// SigLIP 2 lower-cases text before tokenization.
    pub lowercase_text: bool,
    /// Projected embedding width. Read from config when present; the split-tower
    /// fallback is the tower hidden size.
    pub embedding_dim: usize,
    pub visual_model_path: PathBuf,
    pub textual_model_path: PathBuf,
    pub tokenizer_path: PathBuf,
    /// Stable identity used as the `file_embeddings.model_id`.
    pub model_id: String,
}

/// The subset of Hugging Face `preprocessor_config.json` the loader reads.
#[derive(Debug, Default, Deserialize)]
struct PreprocessorConfig {
    #[serde(default)]
    size: Option<SizeField>,
    #[serde(default)]
    image_mean: Option<Vec<f32>>,
    #[serde(default)]
    image_std: Option<Vec<f32>>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum SizeField {
    Square(u32),
    Named { height: u32, width: u32 },
}

impl SizeField {
    fn max_edge(&self) -> u32 {
        match self {
            Self::Square(v) => *v,
            Self::Named { height, width } => (*height).max(*width),
        }
    }
}

/// The subset of `config.json` the loader reads.
#[derive(Debug, Default, Deserialize)]
struct ModelConfig {
    #[serde(default)]
    model_type: Option<String>,
    #[serde(default)]
    text_config: Option<TowerConfig>,
    #[serde(default)]
    vision_config: Option<TowerConfig>,
    /// Present on SigLIP checkpoints; the projected width.
    #[serde(default)]
    projection_dim: Option<usize>,
    /// Present on CLIP checkpoints.
    #[serde(default)]
    projection_dim_clip: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
struct TowerConfig {
    #[serde(default)]
    hidden_size: Option<usize>,
    #[serde(default)]
    max_position_embeddings: Option<usize>,
    #[serde(default)]
    image_size: Option<u32>,
}

/// Errors raised while reading a model directory.
#[derive(Debug, thiserror::Error)]
pub enum SpecError {
    #[error("model directory {0} has no usable ONNX graph (expected visual.onnx/textual.onnx or model.onnx)")]
    MissingGraph(String),
    #[error("model directory {0} has no tokenizer.json")]
    MissingTokenizer(String),
    #[error("failed to read {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse {path}: {source}")]
    Config {
        path: String,
        #[source]
        source: serde_json::Error,
    },
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<Option<T>, SpecError> {
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(path).map_err(|source| SpecError::Io {
        path: path.to_string_lossy().to_string(),
        source,
    })?;
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|source| SpecError::Config {
            path: path.to_string_lossy().to_string(),
            source,
        })
}

fn first_file(dir: &Path, candidates: &[&str]) -> Option<PathBuf> {
    candidates
        .iter()
        .map(|name| dir.join(name))
        .find(|path| path.is_file())
}

/// Derive a model spec from a model directory.
///
/// Layout and architecture are inferred from the files present, not from the
/// directory name, so a renamed folder cannot change how a model is loaded.
pub fn load_spec(dir: &Path) -> Result<EmbeddingModelSpec, SpecError> {
    let tokenizer_path = first_file(dir, &["tokenizer.json"])
        .ok_or_else(|| SpecError::MissingTokenizer(dir.to_string_lossy().to_string()))?;
    let preprocessor: PreprocessorConfig =
        read_json(&dir.join("preprocessor_config.json"))?.unwrap_or_default();
    let config: ModelConfig = read_json(&dir.join("config.json"))?.unwrap_or_default();

    let combined = first_file(
        dir,
        &["model.onnx", "model_int8.onnx", "model_quantized.onnx"],
    );
    let visual = first_file(dir, &["visual.onnx", "vision_model.onnx"]);
    let textual = first_file(dir, &["textual.onnx", "text_model.onnx"]);

    let (layout, visual_model_path, textual_model_path) = match (combined, visual, textual) {
        (Some(model), _, _) => (GraphLayout::Combined, model.clone(), model),
        (None, Some(v), Some(t)) => (GraphLayout::Split, v, t),
        _ => return Err(SpecError::MissingGraph(dir.to_string_lossy().to_string())),
    };

    // SigLIP checkpoints report `model_type: "siglip"`; SigLIP 2 reuses the same
    // type with a SigLIP 2 processor. Anything else is treated as CLIP.
    let is_siglip = config
        .model_type
        .as_deref()
        .map(|t| t.starts_with("siglip"))
        .unwrap_or(false);
    let architecture = if is_siglip {
        ModelArchitecture::Siglip
    } else {
        ModelArchitecture::Clip
    };

    let preprocess = match architecture {
        ModelArchitecture::Siglip => ImagePreprocess {
            image_size: preprocessor
                .size
                .as_ref()
                .map(SizeField::max_edge)
                .or_else(|| config.vision_config.as_ref().and_then(|v| v.image_size))
                .unwrap_or(224),
            // SigLIP normalizes with 0.5/0.5; the model card confirms it.
            mean: preprocessor
                .image_mean
                .as_deref()
                .and_then(|m| <[f32; 3]>::try_from(m).ok())
                .unwrap_or([0.5, 0.5, 0.5]),
            std: preprocessor
                .image_std
                .as_deref()
                .and_then(|s| <[f32; 3]>::try_from(s).ok())
                .unwrap_or([0.5, 0.5, 0.5]),
        },
        ModelArchitecture::Clip => ImagePreprocess {
            image_size: preprocessor
                .size
                .as_ref()
                .map(SizeField::max_edge)
                .unwrap_or(224),
            mean: preprocessor
                .image_mean
                .as_deref()
                .and_then(|m| <[f32; 3]>::try_from(m).ok())
                .unwrap_or([0.481_454_66, 0.457_827_5, 0.408_210_73]),
            std: preprocessor
                .image_std
                .as_deref()
                .and_then(|s| <[f32; 3]>::try_from(s).ok())
                .unwrap_or([0.268_629_54, 0.261_302_6, 0.275_777_1]),
        },
    };

    let text_max_length = config
        .text_config
        .as_ref()
        .and_then(|t| t.max_position_embeddings)
        .filter(|n| *n > 0)
        .unwrap_or(match architecture {
            ModelArchitecture::Siglip => 64,
            ModelArchitecture::Clip => 77,
        });

    let tower_hidden = config
        .text_config
        .as_ref()
        .and_then(|t| t.hidden_size)
        .or_else(|| config.vision_config.as_ref().and_then(|v| v.hidden_size));
    let embedding_dim = config
        .projection_dim
        .or(config.projection_dim_clip)
        .or(tower_hidden)
        .unwrap_or(512);

    let model_id = dir
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("embedding-model")
        .to_string();

    Ok(EmbeddingModelSpec {
        architecture,
        layout,
        preprocess,
        text_max_length,
        lowercase_text: architecture == ModelArchitecture::Siglip,
        embedding_dim,
        visual_model_path,
        textual_model_path,
        tokenizer_path,
        model_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, name: &str, contents: &str) {
        std::fs::write(dir.join(name), contents).unwrap();
    }

    #[test]
    fn siglip2_directory_is_combined_with_05_normalization() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("model.onnx"), b"stub").unwrap();
        write(dir.path(), "tokenizer.json", "{}");
        write(
            dir.path(),
            "config.json",
            r#"{"model_type":"siglip","text_config":{"model_type":"siglip_text_model","vocab_size":256000}}"#,
        );
        write(
            dir.path(),
            "preprocessor_config.json",
            r#"{"size":{"height":224,"width":224},"image_mean":[0.5,0.5,0.5],"image_std":[0.5,0.5,0.5]}"#,
        );

        let spec = load_spec(dir.path()).unwrap();
        assert_eq!(spec.architecture, ModelArchitecture::Siglip);
        assert_eq!(spec.layout, GraphLayout::Combined);
        assert_eq!(spec.preprocess.image_size, 224);
        assert_eq!(spec.preprocess.mean, [0.5, 0.5, 0.5]);
        assert_eq!(spec.text_max_length, 64);
        assert!(spec.lowercase_text);
    }

    #[test]
    fn clip_directory_keeps_split_towers_and_77_tokens() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("visual.onnx"), b"stub").unwrap();
        std::fs::write(dir.path().join("textual.onnx"), b"stub").unwrap();
        write(dir.path(), "tokenizer.json", "{}");

        let spec = load_spec(dir.path()).unwrap();
        assert_eq!(spec.architecture, ModelArchitecture::Clip);
        assert_eq!(spec.layout, GraphLayout::Split);
        assert_eq!(spec.preprocess.mean[0], 0.481_454_66);
        assert_eq!(spec.text_max_length, 77);
        assert!(!spec.lowercase_text);
    }

    #[test]
    fn missing_graph_is_an_error_not_a_default() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "tokenizer.json", "{}");
        let error = load_spec(dir.path()).unwrap_err();
        assert!(matches!(error, SpecError::MissingGraph(_)));
    }

    #[test]
    fn square_size_field_is_accepted() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("model.onnx"), b"stub").unwrap();
        write(dir.path(), "tokenizer.json", "{}");
        write(
            dir.path(),
            "preprocessor_config.json",
            r#"{"size":384,"image_mean":[0.5,0.5,0.5],"image_std":[0.5,0.5,0.5]}"#,
        );
        let spec = load_spec(dir.path()).unwrap();
        assert_eq!(spec.preprocess.image_size, 384);
    }

    #[test]
    fn downloaded_int8_graph_is_recognised_as_combined() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("model_int8.onnx"), b"stub").unwrap();
        write(dir.path(), "tokenizer.json", "{}");
        write(dir.path(), "config.json", r#"{"model_type":"siglip"}"#);
        let spec = load_spec(dir.path()).unwrap();
        assert_eq!(spec.layout, GraphLayout::Combined);
        assert_eq!(spec.visual_model_path, spec.textual_model_path);
    }
}
