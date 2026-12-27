use rstest_bdd_macros::when;

use crate::steps::workflow_helper::{
    find_job_running_tool, find_successful_ci_job, job_needs, load_ci_workflow,
};
use crate::steps::world::RepoInfraWorld;

#[when("the CI workflow executes the path length linter")]
fn ci_runs_path_length_linter(world: &mut RepoInfraWorld) {
    let workflow = load_ci_workflow();
    let job_id = find_job_running_tool(&workflow, "check-path-lengths");
    let (_, gate_job) = find_successful_ci_job(&workflow);
    let needs = job_needs(&gate_job);

    world.path_length_in_gate = needs.contains(&job_id);
    world.path_length_job_id = Some(job_id);
    world.path_length_gate_needs = needs;
}
