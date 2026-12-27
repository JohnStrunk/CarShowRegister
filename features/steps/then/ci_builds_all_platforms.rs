use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::workflow_helper::{find_successful_ci_job, job_needs};
use crate::steps::world::RepoInfraWorld;

const EXPECTED_TARGETS: [(&str, &str); 3] = [
    ("windows-latest", "target/release/car-show-register.exe"),
    ("ubuntu-latest", "target/release/car-show-register"),
    ("macos-15-intel", "target/release/car-show-register"),
];

#[then("the CI build job shall target windows-latest, ubuntu-latest, and macos-15-intel")]
fn ci_builds_all_platforms(world: &RepoInfraWorld) {
    let workflow = world
        .ci_workflow
        .as_ref()
        .expect("CI workflow must be loaded before asserting build matrix");
    let build_job = workflow
        .get("jobs")
        .and_then(|jobs| jobs.get("build"))
        .expect("CI workflow must define a 'build' job");

    let (_, gate_job) = find_successful_ci_job(workflow);
    let needs = job_needs(&gate_job);
    assert!(
        needs.iter().any(|n| n == "build"),
        "Expected 'build' in 'Successful CI' needs: {needs:?}"
    );

    let matrix = build_job
        .get("strategy")
        .and_then(|strategy| strategy.get("matrix"))
        .expect("CI 'build' job must define strategy.matrix");

    let include = matrix
        .get("include")
        .and_then(Value::as_array)
        .expect("CI 'build' job must define strategy.matrix.include array");

    for (runner, expected_binary) in EXPECTED_TARGETS {
        let entry = include
            .iter()
            .find(|item| item.get("os").and_then(Value::as_str) == Some(runner));
        let entry = entry.unwrap_or_else(|| {
            panic!(
                "Expected CI 'build' job matrix.include to contain os '{runner}', found {include:?}"
            )
        });
        let actual_binary = entry.get("binary").and_then(Value::as_str).unwrap_or("");
        assert_eq!(
            actual_binary, expected_binary,
            "Expected binary path '{expected_binary}' for '{runner}', got '{actual_binary}'"
        );
    }
}
