// src/utils/mod.rs
//! Utility functions

/// Stub: Load fonts from manifest files
pub async fn load_fonts() -> Vec<crate::models::LoadedFontFamily> {
    // In real implementation: fetch manifest.json files, parse them
    vec![]
}

/// Stub: Parse manifest JSON into LoadedFontFamily
pub fn parse_manifest(_json: &str) -> Result<crate::models::LoadedFontFamily, String> {
    Err("Not implemented".to_string())
}
