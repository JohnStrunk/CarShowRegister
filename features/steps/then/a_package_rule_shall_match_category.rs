use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("a package rule shall match the \"{category}\" category")]
fn a_package_rule_shall_match_category(world: &mut RepoInfraWorld, category: String) {
    let config = world
        .renovate_config
        .as_ref()
        .expect("Renovate configuration was not evaluated");
    let rules = config
        .get("packageRules")
        .and_then(Value::as_array)
        .expect("Expected 'packageRules' array in Renovate configuration");
    let matching_rule = rules.iter().find(|rule| {
        rule.get("matchCategories")
            .and_then(Value::as_array)
            .is_some_and(|cats| cats.iter().any(|c| c.as_str() == Some(category.as_str())))
    });
    let rule = matching_rule.unwrap_or_else(|| {
        panic!("No package rule matching matchCategories: ['{category}'] found in {rules:?}")
    });
    world.docker_rule = Some(rule.clone());
}
