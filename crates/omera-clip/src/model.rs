use image::DynamicImage;
use ort::session::builder::GraphOptimizationLevel;
use ort::session::Session;
use ort::value::Tensor;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use thiserror::Error;

use crate::preprocess::{l2_normalize, preprocess_image_with};
use crate::tokenizer::{ClipTokenizer, TokenizerError};

#[derive(Error, Debug)]
pub enum ClipError {
    #[error("Failed to load model from {0}: {1}")]
    ModelLoad(String, String),
    #[error("Tokenizer error: {0}")]
    Tokenizer(#[from] TokenizerError),
    #[error("Inference execution failed: {0}")]
    Inference(String),
    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid model input or output shape")]
    InvalidShape,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ClipModelInfo {
    pub model_id: String,
    pub name: String,
    pub folder_path: PathBuf,
    pub visual_model_path: PathBuf,
    pub textual_model_path: PathBuf,
    pub tokenizer_path: PathBuf,
    pub image_size: u32,
    pub embedding_dim: usize,
}

pub struct ClipEngine {
    visual_session: Mutex<Session>,
    textual_session: Mutex<Session>,
    tokenizer: ClipTokenizer,
    spec: crate::spec::EmbeddingModelSpec,
    pub info: ClipModelInfo,
}

impl ClipEngine {
    /// Loads an embedding model from a directory.
    ///
    /// Architecture, preprocessing, text length and ONNX layout come from the
    /// directory's config files (`EmbeddingModelSpec`), so CLIP and SigLIP
    /// share this loader and a combined graph is accepted.
    pub fn load_from_dir(dir: &Path) -> Result<Self, ClipError> {
        let spec = crate::spec::load_spec(dir)
            .map_err(|e| ClipError::ModelLoad(dir.to_string_lossy().to_string(), e.to_string()))?;

        let tokenizer =
            ClipTokenizer::from_file_with_limit(&spec.tokenizer_path, spec.text_max_length)?;

        let load_session = |path: &Path| -> Result<Session, ClipError> {
            Session::builder()
                .map_err(|e| {
                    ClipError::ModelLoad(path.to_string_lossy().to_string(), e.to_string())
                })?
                .with_optimization_level(GraphOptimizationLevel::Level3)
                .map_err(|e| {
                    ClipError::ModelLoad(path.to_string_lossy().to_string(), e.to_string())
                })?
                .with_intra_threads(4)
                .map_err(|e| {
                    ClipError::ModelLoad(path.to_string_lossy().to_string(), e.to_string())
                })?
                .commit_from_file(path)
                .map_err(|e| {
                    ClipError::ModelLoad(path.to_string_lossy().to_string(), e.to_string())
                })
        };

        let visual_session = load_session(&spec.visual_model_path)?;
        let textual_session = load_session(&spec.textual_model_path)?;

        let info = ClipModelInfo {
            model_id: spec.model_id.clone(),
            name: spec.model_id.clone(),
            folder_path: dir.to_path_buf(),
            visual_model_path: spec.visual_model_path.clone(),
            textual_model_path: spec.textual_model_path.clone(),
            tokenizer_path: spec.tokenizer_path.clone(),
            image_size: spec.preprocess.image_size,
            embedding_dim: spec.embedding_dim,
        };

        Ok(Self {
            visual_session: Mutex::new(visual_session),
            textual_session: Mutex::new(textual_session),
            tokenizer,
            spec,
            info,
        })
    }

    /// Encode an image to a normalized embedding vector.
    ///
    /// A combined graph runs both inputs and reads the projected
    /// `image_embeds`. Split graphs keep the pre-existing tower-output
    /// behaviour so first-generation CLIP indexes stay valid.
    pub fn encode_image(&self, img: &DynamicImage) -> Result<Vec<f32>, ClipError> {
        let (shape, data) = preprocess_image_with(
            img,
            self.spec.preprocess.image_size,
            self.spec.preprocess.mean,
            self.spec.preprocess.std,
        );
        let shape_dims: Vec<i64> = shape.into_iter().map(|v| v as i64).collect();
        let tensor = Tensor::from_array((shape_dims, data.into_boxed_slice()))
            .map_err(|e| ClipError::Inference(e.to_string()))?;

        let mut session = self
            .visual_session
            .lock()
            .map_err(|e| ClipError::Inference(e.to_string()))?;

        let input_name = session
            .inputs()
            .first()
            .map(|inp| inp.name().to_string())
            .unwrap_or_else(|| "pixel_values".to_string());

        let outputs = if self.spec.layout == crate::spec::GraphLayout::Combined {
            // The combined graph also declares `input_ids`; feed a single
            // start token so the text tower has a valid, cheap input.
            let text_input = session
                .inputs()
                .iter()
                .find(|inp| inp.name().contains("ids"))
                .map(|inp| inp.name().to_string());
            match text_input {
                Some(text_name) => {
                    let ids = Tensor::from_array((
                        [1i64, 1i64],
                        vec![self.tokenizer.start_token_id()].into_boxed_slice(),
                    ))
                    .map_err(|e| ClipError::Inference(e.to_string()))?;
                    session
                        .run(ort::inputs![input_name => tensor, text_name.as_str() => ids])
                        .map_err(|e| ClipError::Inference(e.to_string()))?
                }
                None => session
                    .run(ort::inputs![input_name => tensor])
                    .map_err(|e| ClipError::Inference(e.to_string()))?,
            }
        } else {
            session
                .run(ort::inputs![input_name => tensor])
                .map_err(|e| ClipError::Inference(e.to_string()))?
        };

        let raw = extract_embedding(&outputs, &["image_embeds", "pooler_output"])?;
        Ok(l2_normalize(&raw))
    }

    /// Encode a text query to a normalized embedding vector.
    pub fn encode_text(&self, text: &str) -> Result<Vec<f32>, ClipError> {
        let prepared = if self.spec.lowercase_text {
            text.to_lowercase()
        } else {
            text.to_string()
        };
        let (input_ids, attention_mask) = self.tokenizer.encode_text(&prepared)?;

        let ids_tensor = Tensor::from_array((
            [1i64, self.tokenizer.max_length as i64],
            input_ids.into_boxed_slice(),
        ))
        .map_err(|e| ClipError::Inference(e.to_string()))?;

        let mask_tensor = Tensor::from_array((
            [1i64, self.tokenizer.max_length as i64],
            attention_mask.into_boxed_slice(),
        ))
        .map_err(|e| ClipError::Inference(e.to_string()))?;

        let mut session = self
            .textual_session
            .lock()
            .map_err(|e| ClipError::Inference(e.to_string()))?;

        let input_names: Vec<String> = session
            .inputs()
            .iter()
            .map(|inp| inp.name().to_string())
            .collect();

        let outputs = if input_names.len() >= 2 {
            // Usually [input_ids, attention_mask]
            let id_name = input_names
                .iter()
                .find(|n| n.contains("ids"))
                .cloned()
                .unwrap_or_else(|| input_names[0].clone());
            let mask_name = input_names
                .iter()
                .find(|n| n.contains("mask"))
                .cloned()
                .unwrap_or_else(|| input_names[1].clone());

            session
                .run(ort::inputs![id_name => ids_tensor, mask_name => mask_tensor])
                .map_err(|e| ClipError::Inference(e.to_string()))?
        } else {
            let id_name = input_names
                .first()
                .cloned()
                .unwrap_or_else(|| "input_ids".to_string());
            session
                .run(ort::inputs![id_name => ids_tensor])
                .map_err(|e| ClipError::Inference(e.to_string()))?
        };

        let raw = extract_embedding(&outputs, &["text_embeds", "pooler_output"])?;
        Ok(l2_normalize(&raw))
    }
}

/// Pull the named embedding output, falling back to the first output.
fn extract_embedding(
    outputs: &ort::session::SessionOutputs<'_>,
    preferred: &[&str],
) -> Result<Vec<f32>, ClipError> {
    for name in preferred {
        if let Some(tensor) = outputs.get(*name) {
            let (_, data) = tensor
                .try_extract_tensor::<f32>()
                .map_err(|e| ClipError::Inference(e.to_string()))?;
            return Ok(data.to_vec());
        }
    }
    let (_, data) = outputs[0]
        .try_extract_tensor::<f32>()
        .map_err(|e| ClipError::Inference(e.to_string()))?;
    Ok(data.to_vec())
}
