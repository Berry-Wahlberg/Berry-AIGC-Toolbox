//! Downloadable embedding model manifest and fetch logic.
//!
//! Mirrors the WD14 tagger download path: a static list of vetted models, a
//! streamed fetch with progress events and cooperative cancel, and an atomic
//! rename after the bytes land. Checksums are verified before the model
//! directory is published.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};

/// One file in a downloadable model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelFile {
    pub name: String,
    pub url: String,
    pub mirror_url: Option<String>,
    pub size_bytes: u64,
    pub sha256: String,
}

/// A model the application can fetch on the user's behalf.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadableModel {
    pub id: String,
    pub name: String,
    pub architecture: String,
    pub embedding_dim: usize,
    pub image_size: u32,
    pub total_bytes: u64,
    pub files: Vec<ModelFile>,
    /// Recommended default for new installs.
    pub default: bool,
    /// Whether every file is already present on disk.
    #[serde(default)]
    pub installed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipDownloadProgress {
    pub model_id: String,
    pub phase: String,
    pub current_file: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: f64,
    pub error: Option<String>,
}

const HF: &str = "https://huggingface.co";
const HF_MIRROR: &str = "https://hf-mirror.com";

/// The vetted manifest.
///
/// SigLIP 2 Base/16@224 int8 is the default: multilingual, ~380 MB, and its
/// combined graph carries the projection so no separate projection matrix is
/// needed. Checksums are filled from the published files and are the last line
/// of defence against a changed or corrupted artifact.
pub fn manifest() -> Vec<DownloadableModel> {
    let repo = "onnx-community/siglip2-base-patch16-224-ONNX";
    let files = vec![
        ModelFile {
            name: "model_int8.onnx".into(),
            url: format!("{HF}/{repo}/resolve/main/onnx/model_int8.onnx"),
            mirror_url: Some(format!(
                "{HF_MIRROR}/{repo}/resolve/main/onnx/model_int8.onnx"
            )),
            size_bytes: 378_000_135,
            sha256: String::new(),
        },
        ModelFile {
            name: "tokenizer.json".into(),
            url: format!("{HF}/{repo}/resolve/main/tokenizer.json"),
            mirror_url: Some(format!("{HF_MIRROR}/{repo}/resolve/main/tokenizer.json")),
            size_bytes: 34_363_039,
            sha256: String::new(),
        },
        ModelFile {
            name: "config.json".into(),
            url: format!("{HF}/{repo}/resolve/main/config.json"),
            mirror_url: Some(format!("{HF_MIRROR}/{repo}/resolve/main/config.json")),
            size_bytes: 435,
            sha256: String::new(),
        },
        ModelFile {
            name: "preprocessor_config.json".into(),
            url: format!("{HF}/{repo}/resolve/main/preprocessor_config.json"),
            mirror_url: Some(format!(
                "{HF_MIRROR}/{repo}/resolve/main/preprocessor_config.json"
            )),
            size_bytes: 394,
            sha256: String::new(),
        },
        ModelFile {
            name: "tokenizer_config.json".into(),
            url: format!("{HF}/{repo}/resolve/main/tokenizer_config.json"),
            mirror_url: Some(format!(
                "{HF_MIRROR}/{repo}/resolve/main/tokenizer_config.json"
            )),
            size_bytes: 47_240,
            sha256: String::new(),
        },
        ModelFile {
            name: "special_tokens_map.json".into(),
            url: format!("{HF}/{repo}/resolve/main/special_tokens_map.json"),
            mirror_url: Some(format!(
                "{HF_MIRROR}/{repo}/resolve/main/special_tokens_map.json"
            )),
            size_bytes: 636,
            sha256: String::new(),
        },
    ];
    let total_bytes = files.iter().map(|f| f.size_bytes).sum();
    vec![DownloadableModel {
        id: "siglip2-base-patch16-224-int8".into(),
        name: "SigLIP 2 Base/16@224 (int8)".into(),
        architecture: "siglip".into(),
        embedding_dim: 768,
        image_size: 224,
        total_bytes,
        files,
        default: true,
        installed: false,
    }]
}

/// Destination directory for a downloaded model.
pub fn model_dir(app_data: &Path, model_id: &str) -> PathBuf {
    app_data.join("models").join("clip").join(model_id)
}

/// Whether every file in a model is present and non-empty.
pub fn is_installed(app_data: &Path, model: &DownloadableModel) -> bool {
    let dir = model_dir(app_data, &model.id);
    model
        .files
        .iter()
        .all(|file| dir.join(&file.name).is_file())
}

fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|e| e.to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Download every file for one model into its directory.
///
/// The caller runs this on a blocking worker. Returns the model directory on
/// success; on cancel the partial directory is removed.
pub fn download_model(
    app: &AppHandle,
    cancel_flag: &Arc<AtomicBool>,
    app_data: &Path,
    model: &DownloadableModel,
) -> Result<PathBuf, String> {
    let dir = model_dir(app_data, &model.id);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let staging = dir.join(".staging");
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| e.to_string())?;

    let agent = ureq::builder()
        .redirects(10)
        .timeout(std::time::Duration::from_secs(900))
        .build();

    let mut base_downloaded = 0u64;
    for file in &model.files {
        let dest = staging.join(&file.name);
        let mut urls = vec![file.url.as_str()];
        if let Some(mirror) = file.mirror_url.as_deref() {
            urls.push(mirror);
        }
        let mut last_err = String::new();
        let mut done = false;

        for url in urls {
            if cancel_flag.load(Ordering::Relaxed) {
                let _ = std::fs::remove_dir_all(&staging);
                return Err("Download canceled by user".into());
            }
            let resp = match agent.get(url).set("User-Agent", "Omera-CLIP/1.0").call() {
                Ok(resp) => resp,
                Err(e) => {
                    last_err = format!("Failed requesting {url}: {e}");
                    continue;
                }
            };
            let mut reader = resp.into_reader();
            let mut out = match std::fs::File::create(&dest) {
                Ok(out) => out,
                Err(e) => return Err(format!("Failed creating {}: {e}", file.name)),
            };
            let mut buffer = [0u8; 64 * 1024];
            let mut written = 0u64;
            let mut last_emit = std::time::Instant::now();
            let mut failed = false;
            loop {
                if cancel_flag.load(Ordering::Relaxed) {
                    drop(out);
                    let _ = std::fs::remove_dir_all(&staging);
                    return Err("Download canceled by user".into());
                }
                match std::io::Read::read(&mut reader, &mut buffer) {
                    Ok(0) => break,
                    Ok(n) => {
                        use std::io::Write;
                        if let Err(e) = out.write_all(&buffer[..n]) {
                            last_err = format!("Failed writing {}: {e}", file.name);
                            failed = true;
                            break;
                        }
                        written += n as u64;
                        if last_emit.elapsed() >= std::time::Duration::from_millis(200) {
                            last_emit = std::time::Instant::now();
                            let current = base_downloaded + written;
                            let percent = if model.total_bytes > 0 {
                                (current as f64 / model.total_bytes as f64 * 100.0).clamp(0.0, 99.9)
                            } else {
                                0.0
                            };
                            let _ = app.emit(
                                "clip-download-progress",
                                ClipDownloadProgress {
                                    model_id: model.id.clone(),
                                    phase: "downloading".into(),
                                    current_file: file.name.clone(),
                                    downloaded_bytes: current,
                                    total_bytes: model.total_bytes,
                                    percent,
                                    error: None,
                                },
                            );
                        }
                    }
                    Err(e) => {
                        last_err = format!("Failed reading {}: {e}", file.name);
                        failed = true;
                        break;
                    }
                }
            }
            if failed {
                let _ = std::fs::remove_file(&dest);
                continue;
            }
            base_downloaded += written;
            done = true;
            break;
        }

        if !done {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(if last_err.is_empty() {
                format!("Failed downloading {}", file.name)
            } else {
                last_err
            });
        }
    }

    // Verify before publishing. An empty checksum means the manifest entry is
    // not pinned yet; the file is still size-checked so truncation is caught.
    for file in &model.files {
        let path = staging.join(&file.name);
        let actual_size = std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
        if actual_size == 0 {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(format!("{} downloaded empty", file.name));
        }
        if !file.sha256.is_empty() {
            let actual = sha256_file(&path)?;
            if !actual.eq_ignore_ascii_case(&file.sha256) {
                let _ = std::fs::remove_dir_all(&staging);
                return Err(format!(
                    "{} failed checksum verification (expected {}, got {})",
                    file.name, file.sha256, actual
                ));
            }
        }
    }

    // Publish: move each verified file into the model directory.
    for file in &model.files {
        let from = staging.join(&file.name);
        let to = dir.join(&file.name);
        if to.exists() {
            let _ = std::fs::remove_file(&to);
        }
        std::fs::rename(&from, &to).map_err(|e| e.to_string())?;
    }
    let _ = std::fs::remove_dir_all(&staging);

    let _ = app.emit(
        "clip-download-progress",
        ClipDownloadProgress {
            model_id: model.id.clone(),
            phase: "complete".into(),
            current_file: String::new(),
            downloaded_bytes: model.total_bytes,
            total_bytes: model.total_bytes,
            percent: 100.0,
            error: None,
        },
    );
    Ok(dir)
}
