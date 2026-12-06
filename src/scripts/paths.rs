#![allow(unused)]
use std::path::PathBuf;

pub struct Paths {
    pub source_dir: PathBuf,
    pub scripts_dir: PathBuf,
    pub config_dir: PathBuf,
    pub assets_dir: PathBuf,
    pub file_flx_config: PathBuf,
    pub file_flx_query: PathBuf,
}


pub fn paths() -> Paths {
    let manifest_dir: PathBuf = std::env::var("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));

    let source_dir: PathBuf = manifest_dir.join("src");
    let scripts_dir: PathBuf = source_dir.join("scripts");

    let config_dir: PathBuf = dirs::home_dir()
        .expect("\n[ERROR] home_dir not found\n")
        .join(".config")
        .join("FLX");

    let assets_dir: PathBuf = manifest_dir.join("assets");

    let file_flx_config: PathBuf = config_dir.join("flx.lua");
    let file_flx_query: PathBuf = scripts_dir.join("flx_query.lua");

    Paths {
        source_dir,
        scripts_dir,
        config_dir,
        assets_dir,
        file_flx_config,
        file_flx_query,
    }
}   