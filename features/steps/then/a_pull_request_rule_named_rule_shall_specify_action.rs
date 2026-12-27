use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("a pull request rule named \"{rule_name}\" shall specify the \"{action}\" action")]
fn a_pull_request_rule_named_rule_shall_specify_action(
    world: &RepoInfraWorld,
    rule_name: String,
    action: String,
) {
    let config = world
        .mergify_config
        .as_ref()
        .expect("Mergify configuration was not evaluated");
    let rules = config
        .get("pull_request_rules")
        .and_then(Value::as_array)
        .expect("Expected 'pull_request_rules' array in Mergify configuration");
    let matching_rule = rules
        .iter()
        .find(|rule| rule.get("name").and_then(Value::as_str) == Some(rule_name.as_str()))
        .unwrap_or_else(|| panic!("No pull_request_rules found named '{rule_name}' in: {rules:?}"));
    let actions = matching_rule
        .get("actions")
        .and_then(Value::as_object)
        .unwrap_or_else(|| panic!("Expected 'actions' mapping in rule: {matching_rule:?}"));
    assert!(
        actions.contains_key(&action),
        "Expected action '{action}' in rule actions: {actions:?}"
    );
}
