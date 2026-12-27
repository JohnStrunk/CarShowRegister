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

    let run_script = job
        .get("steps")
        .and_then(Value::as_array)
        .and_then(|steps| steps.first())
        .and_then(|step| step.get("run"))
        .and_then(Value::as_str)
        .expect("'Successful CI' job must define a shell evaluation step");
    for status in ["'failure'", "'cancelled'", "'skipped'"] {
        assert!(
            run_script.contains(&format!("contains(needs.*.result, {status})")),
            "'Successful CI' script must fail on {status} in needs.*.result:\n{run_script}"
        );
    }
    assert!(
        run_script.contains("exit 1") && run_script.contains("exit 0"),
        "'Successful CI' script must exit 1 on failure and exit 0 on success:\n{run_script}"
    );

    world.gate_executed = true;
    world.actual_conclusion = Some(evaluate_gate_conclusion(&world.job_results).to_string());
}
