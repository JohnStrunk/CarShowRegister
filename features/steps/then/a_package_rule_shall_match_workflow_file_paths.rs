use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("a package rule shall match workflow file paths")]
fn a_package_rule_shall_match_workflow_file_paths(world: &mut RepoInfraWorld) {
    let config = world
        .renovate_config
        .as_ref()
        .expect("Renovate configuration was not evaluated");
    let rules = config
        .get("packageRules")
        .and_then(Value::as_array)
        .expect("Expected 'packageRules' array in Renovate configuration");
    let matching_rule = rules.iter().find(|rule| {
        rule.get("matchFileNames")
            .and_then(Value::as_array)
            .is_some_and(|names| {
                names
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|name| name.contains(".github/workflows"))
            })
    });
    let rule = matching_rule.unwrap_or_else(|| {
        panic!("No package rule matching matchFileNames with .github/workflows found in: {rules:?}")
    });
    world.workflow_package_rule = Some(rule.clone());
}
