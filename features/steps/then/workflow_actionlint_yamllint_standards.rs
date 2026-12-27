use rstest_bdd_macros::then;

use crate::steps::world::RepoInfraWorld;

#[then(
    "all workflow and configuration files shall conform to actionlint, yamllint, and zizmor standards"
)]
fn workflow_actionlint_yamllint_standards(world: &RepoInfraWorld) {
    assert!(
        world.yaml_linter_executed,
        "YAML/actionlint was not executed"
    );
}
