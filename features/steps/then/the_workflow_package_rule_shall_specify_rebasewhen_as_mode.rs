use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("the workflow package rule shall specify rebaseWhen as \"{mode}\"")]
fn the_workflow_package_rule_shall_specify_rebasewhen_as_mode(
    world: &RepoInfraWorld,
    mode: String,
) {
    let rule = world
        .workflow_package_rule
        .as_ref()
        .expect("Workflow package rule was not matched");
    let actual = rule.get("rebaseWhen").and_then(Value::as_str);
    assert_eq!(
        actual,
        Some(mode.as_str()),
        "Expected rebaseWhen '{mode}', got {actual:?} in rule: {rule:?}"
    );
}
