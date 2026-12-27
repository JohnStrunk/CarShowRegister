use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::mergify_helper::get_default_queue_rule;
use crate::steps::world::RepoInfraWorld;

#[then("the default queue rule shall require check-success for \"{check_name}\"")]
fn the_default_queue_rule_shall_require_check_success_for_check(
    world: &RepoInfraWorld,
    check_name: String,
) {
    let config = world
        .mergify_config
        .as_ref()
        .expect("Mergify configuration was not evaluated");
    let queue_rule = get_default_queue_rule(config);
    let conditions = queue_rule
        .get("queue_conditions")
        .and_then(Value::as_array)
        .expect("Expected 'queue_conditions' array in default queue rule");

    let unquoted = format!("check-success={check_name}");
    let quoted = format!("check-success=\"{check_name}\"");
    let found = conditions
        .iter()
        .filter_map(Value::as_str)
        .any(|cond| cond.contains(&unquoted) || cond.contains(&quoted));
    assert!(
        found,
        "Expected check-success for '{check_name}' in queue_conditions: {conditions:?}"
    );
}
