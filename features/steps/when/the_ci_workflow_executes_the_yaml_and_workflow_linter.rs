use rstest_bdd_macros::when;

use crate::steps::workflow_helper::{find_job_running_tool, load_ci_workflow};
use crate::steps::world::RepoInfraWorld;

#[when("the CI workflow executes the YAML and workflow linter")]
fn the_ci_workflow_executes_the_yaml_and_workflow_linter(world: &mut RepoInfraWorld) {
    let workflow = load_ci_workflow();
    find_job_running_tool(&workflow, "actionlint");
    find_job_running_tool(&workflow, "yamllint");
    world.yaml_linter_executed = true;
}
