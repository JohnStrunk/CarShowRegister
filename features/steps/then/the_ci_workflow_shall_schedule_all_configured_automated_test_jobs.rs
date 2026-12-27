use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::workflow_helper::{find_successful_ci_job, job_needs, load_ci_workflow};

#[then("the CI workflow shall schedule all configured automated test jobs")]
fn the_ci_workflow_shall_schedule_all_configured_automated_test_jobs() {
    let workflow = load_ci_workflow();
    let jobs = workflow
        .get("jobs")
        .and_then(Value::as_object)
        .expect("CI workflow must define a 'jobs' mapping");
    assert!(
        jobs.contains_key("test"),
        "Expected automated test job 'test' in workflow jobs"
    );
    let (_, gate_job) = find_successful_ci_job(&workflow);
    let needs = job_needs(&gate_job);
    assert!(
        needs.iter().any(|n| n == "test"),
        "Expected 'test' in 'Successful CI' needs: {needs:?}"
    );
}
