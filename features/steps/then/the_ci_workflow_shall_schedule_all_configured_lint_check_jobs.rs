use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::workflow_helper::{find_successful_ci_job, job_needs, load_ci_workflow};

#[then("the CI workflow shall schedule all configured lint check jobs")]
fn the_ci_workflow_shall_schedule_all_configured_lint_check_jobs() {
    let workflow = load_ci_workflow();
    let jobs = workflow
        .get("jobs")
        .and_then(Value::as_object)
        .expect("CI workflow must define a 'jobs' mapping");
    let (_, gate_job) = find_successful_ci_job(&workflow);
    let needs = job_needs(&gate_job);
    for expected_job in [
        "lint-markdown",
        "lint-yaml-and-workflows",
        "lint-shell",
        "lint-path-length",
    ] {
        assert!(
            jobs.contains_key(expected_job),
            "Expected lint job '{expected_job}' in workflow jobs"
        );
        assert!(
            needs.iter().any(|n| n == expected_job),
            "Expected lint job '{expected_job}' in 'Successful CI' needs: {needs:?}"
        );
    }
}
