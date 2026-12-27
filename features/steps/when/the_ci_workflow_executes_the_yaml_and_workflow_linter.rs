use rstest_bdd_macros::when;
use serde_json::Value;

use crate::steps::workflow_helper::{find_job_running_tool, load_ci_workflow};
use crate::steps::world::RepoInfraWorld;

#[when("the CI workflow executes the YAML and workflow linter")]
fn the_ci_workflow_executes_the_yaml_and_workflow_linter(world: &mut RepoInfraWorld) {
    let workflow = load_ci_workflow();
    find_job_running_tool(&workflow, "actionlint");
    find_job_running_tool(&workflow, "yamllint");
    let zizmor_job_id = find_job_running_tool(&workflow, "zizmor");

    let zizmor_step = workflow
        .get("jobs")
        .and_then(|jobs| jobs.get(&zizmor_job_id))
        .and_then(|job| job.get("steps"))
        .and_then(Value::as_array)
        .and_then(|steps| {
            steps.iter().find(|step| {
                step.get("uses")
                    .and_then(Value::as_str)
                    .is_some_and(|u| u.starts_with("zizmorcore/zizmor-action@"))
            })
        })
        .expect("CI zizmor step must use zizmorcore/zizmor-action@");

    let with_map = zizmor_step
        .get("with")
        .and_then(Value::as_object)
        .expect("CI zizmor step must define a 'with' mapping");

    assert_eq!(
        with_map.get("advanced-security").and_then(Value::as_bool),
        Some(false),
        "CI zizmor step must set 'with.advanced-security' to false"
    );
    assert_eq!(
        with_map.get("strict-collection").and_then(Value::as_bool),
        Some(true),
        "CI zizmor step must set 'with.strict-collection' to true"
    );

    world.yaml_linter_executed = true;
}
