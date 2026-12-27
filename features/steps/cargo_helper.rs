use std::fs;
use std::path::PathBuf;

use toml::Value;

use super::workflow_helper::get_repo_root;

pub fn cargo_config_path() -> PathBuf {
    get_repo_root().join(".cargo").join("config.toml")
}

pub fn load_cargo_config() -> Value {
    let path = cargo_config_path();
    assert!(
        path.exists(),
        "Cargo configuration file not found at {}",
        path.display()
    );
    let content = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("Failed to read {}: {err}", path.display()));
    toml::from_str(&content)
        .unwrap_or_else(|err| panic!("Failed to parse TOML {}: {err}", path.display()))
}

pub fn assert_rust_toolchain_supports_cooldown() {
    let path = get_repo_root().join("rust-toolchain.toml");
    let content = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("Failed to read {}: {err}", path.display()));
    let value: Value = toml::from_str(&content)
        .unwrap_or_else(|err| panic!("Failed to parse TOML {}: {err}", path.display()));
    let channel = value
        .get("toolchain")
        .and_then(|tc| tc.get("channel"))
        .and_then(Value::as_str)
        .expect("rust-toolchain.toml must specify toolchain.channel");
    let mut parts = channel.split('.');
    let major: u32 = parts
        .next()
        .and_then(|p| p.parse().ok())
        .unwrap_or_else(|| panic!("Expected numeric channel version, got '{channel}'"));
    let minor: u32 = parts
        .next()
        .and_then(|p| p.parse().ok())
        .unwrap_or_else(|| panic!("Expected numeric channel version, got '{channel}'"));
    assert!(
        (major, minor) >= (1, 100),
        "rust-toolchain.toml channel '{channel}' must be >= 1.100 to enforce Cargo min-publish-age"
    );
}
