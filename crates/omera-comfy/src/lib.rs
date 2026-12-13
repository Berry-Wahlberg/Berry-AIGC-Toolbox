//! Bounded, read-only ComfyUI monitoring independent of Tauri and library storage.
pub mod input;
pub mod monitor;
pub mod protocol;
pub mod upload;

#[cfg(test)]
mod tests;
