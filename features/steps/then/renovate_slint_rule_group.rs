use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("the Slint package rule shall specify a group name")]
fn the_slint_package_rule_shall_specify_a_group_name(world: &RepoInfraWorld) {
    let rule = world
        .slint_package_rule
        .as_ref()
        .expect("Slint package rule was not matched");
    let group_name = rule.get("groupName").and_then(Value::as_str);
    assert!(
        group_name.is_some_and(|name| !name.trim().is_empty()),
        "Expected non-empty 'groupName' in rule: {rule:?}"
    );
}
