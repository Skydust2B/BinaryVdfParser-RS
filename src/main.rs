use std::env;
use std::fs::File;
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;
use log::info;
use crate::binary_vdf_parser::print_binary_vdf;
use crate::steam_appinfo_vdf_parser::parse_appinfo;
use crate::steam_packageinfo_vdf_parser::parse_packageinfo;

mod steam_packageinfo_vdf_parser;
mod steam_appinfo_vdf_parser;
mod binary_vdf_parser;

pub fn get_steam_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let base = PathBuf::from(home);
    // Common Linux locations (the first usually exists)
    let candidates = [
        base.join(".local/share/Steam"),
        base.join(".steam/steam"),
    ];
    candidates.into_iter().find(|p| p.exists())
}

fn main() {
    let rust_log = env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string());
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(format!("{},tracing=warn", rust_log)))
        .init();

    info!("RUST_LOG: {}", rust_log);

    let mut pkg_file = File::open(get_steam_path().unwrap().join("appcache/packageinfo.vdf")).unwrap();
    let parsed = parse_packageinfo(&mut pkg_file).unwrap();
    info!("parsed packageinfo: {:?}", parsed.packages.len());

    let mut pkg_file = File::open(get_steam_path().unwrap().join("appcache/appinfo.vdf")).unwrap();
    let parsed = parse_appinfo(&mut pkg_file).unwrap();
    info!("parsed app_info {}", parsed.apps.len());
    info!("sum data: {:?}", parsed.apps);
}
