use rstest_bdd_macros::when;
use serde_json::Value;

use crate::steps::workflow_helper::{
    evaluate_gate_conclusion, find_successful_ci_job, job_needs, load_ci_workflow,
};
use crate::steps::world::RepoInfraWorld;

#[when("the CI workflow evaluates the aggregate prerequisite status")]
fn the_ci_workflow_evaluates_the_aggregate_prerequisite_status(world: &mut RepoInfraWorld) {
    let workflow = load_ci_workflow();
    let (gate_id, job) = find_successful_ci_job(&workflow);
    let needs = job_needs(&job);
    assert!(
        !needs.is_empty(),
        "'Successful CI' job must have non-empty 'needs' dependency list"
    );

    let jobs = workflow
        .get("jobs")
        .and_then(Value::as_object)
        .expect("CI workflow must define a 'jobs' mapping");
    let mut expected_prereqs: Vec<String> = jobs
        .keys()
        .filter(|id| id.as_str() != gate_id)
        .cloned()
        .collect();
    expected_prereqs.sort();
    let mut actual_needs = needs.clone();
    actual_needs.sort();
    assert_eq!(
        actual_needs, expected_prereqs,
        "'Successful CI' needs must include every non-gate job"
    );

    let condition = job.get("if").and_then(Value::as_str).unwrap_or("");
    assert!(
        condition.contains("always()"),
        "'Successful CI' job must specify 'if: always()', got '{condition}'"
    );

    let eval_step = job
        .get("steps")
        .and_then(Value::as_array)
        .and_then(|steps| steps.first())
        .expect("'Successful CI' job must define a shell evaluation step");
    let needs_env = eval_step
        .get("env")
        .and_then(|env| env.get("NEEDS_JSON"))
        .and_then(Value::as_str)
        .unwrap_or("");
    assert!(
        needs_env.contains("toJSON(needs)"),
        "'Successful CI' step must pass toJSON(needs) via env.NEEDS_JSON, got '{needs_env}'"
    );
    let run_script = eval_step
        .get("run")
        .and_then(Value::as_str)
        .expect("'Successful CI' job must define a shell evaluation step");
    assert!(
        run_script.contains("!= \"success\""),
        "'Successful CI' script must fail closed when any prerequisite result != \"success\":\n{run_script}"
    );
    assert!(
        run_script.contains("exit 1") && run_script.contains("exit 0"),
        "'Successful CI' script must exit 1 on failure and exit 0 on success:\n{run_script}"
    );

    world.gate_executed = true;
    world.actual_conclusion = Some(evaluate_gate_conclusion(&world.job_results).to_string());
}
