use serde_json::Value;

use super::workflow_helper::{get_repo_root, load_yaml_mapping};

pub fn load_mergify_config() -> Value {
    let path = get_repo_root().join(".github").join("mergify.yml");
    load_yaml_mapping(&path, "Mergify configuration")
}

pub fn get_default_queue_rule(config: &Value) -> &Value {
    let rules = config
        .get("queue_rules")
        .and_then(Value::as_array)
        .expect("Expected 'queue_rules' array in Mergify configuration");
    rules
        .iter()
        .find(|rule| rule.get("name").and_then(Value::as_str) == Some("default"))
        .unwrap_or_else(|| panic!("Default queue rule not found in queue_rules: {rules:?}"))
}
