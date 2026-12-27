use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::mergify_helper::get_default_queue_rule;
use crate::steps::world::RepoInfraWorld;

#[then("the default queue rule shall allow trusted authors or approved reviews")]
fn the_default_queue_rule_shall_allow_trusted_authors_or_approved_reviews(world: &RepoInfraWorld) {
    let config = world
        .mergify_config
        .as_ref()
        .expect("Mergify configuration was not evaluated");
    let queue_rule = get_default_queue_rule(config);
    let conditions = queue_rule
        .get("queue_conditions")
        .and_then(Value::as_array)
        .expect("Expected 'queue_conditions' array in default queue rule");

    let found_or = conditions.iter().any(|cond| {
        cond.get("or")
            .and_then(Value::as_array)
            .is_some_and(|or_list| {
                let has_author = or_list
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|item| item.contains("author="));
                let has_reviews = or_list
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|item| item.contains("approved-reviews-by"));
                has_author && has_reviews
            })
    });
    assert!(
        found_or,
        "Expected 'or' block with author and approved-reviews conditions in queue_conditions: {conditions:?}"
    );
}
