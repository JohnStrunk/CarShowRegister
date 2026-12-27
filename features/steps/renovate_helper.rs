use std::fs;

use serde_json::Value;

use super::workflow_helper::get_repo_root;

pub fn load_renovate_config() -> Value {
    let github_dir = get_repo_root().join(".github");
    let json5_path = github_dir.join("renovate.json5");
    let path = if json5_path.exists() {
        json5_path
    } else {
        github_dir.join("renovate.json")
    };
    assert!(
        path.exists(),
        "Renovate configuration file not found at {}",
        path.display()
    );
    let content = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("Failed to read {}: {err}", path.display()));
    let value: Value = json5::from_str(&content)
        .unwrap_or_else(|err| panic!("Failed to parse JSON5 {}: {err}", path.display()));
    assert!(
        value.is_object(),
        "Expected JSON object in {}, got {value:?}",
        path.display()
    );
    value
}
