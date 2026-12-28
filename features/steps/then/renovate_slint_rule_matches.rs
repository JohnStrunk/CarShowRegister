use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("a package rule shall match Slint Cargo crates by source URL")]
fn a_package_rule_shall_match_slint_cargo_crates_by_source_url(world: &mut RepoInfraWorld) {
    let config = world
        .renovate_config
        .as_ref()
        .expect("Renovate configuration was not evaluated");
    let rules = config
        .get("packageRules")
        .and_then(Value::as_array)
        .expect("Expected 'packageRules' array in Renovate configuration");
    let matching_rule = rules.iter().find(|rule| {
        let matches_cargo = rule
            .get("matchManagers")
            .and_then(Value::as_array)
            .is_some_and(|managers| {
                managers
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|m| m == "cargo")
            });
        let matches_source = rule
            .get("matchSourceUrls")
            .and_then(Value::as_array)
            .is_some_and(|urls| {
                urls.iter()
                    .filter_map(Value::as_str)
                    .any(|u| u == "https://github.com/slint-ui/slint")
            });
        matches_cargo && matches_source
    });
    let rule = matching_rule.unwrap_or_else(|| {
        panic!(
            "No package rule matching matchManagers=['cargo'] and matchSourceUrls=['https://github.com/slint-ui/slint'] found in: {rules:?}"
        )
    });
    world.slint_package_rule = Some(rule.clone());
}
