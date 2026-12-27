use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("the CI build job shall compile and upload each platform binary as a workflow artifact")]
fn ci_uploads_binary_artifacts(world: &RepoInfraWorld) {
    let workflow = world
        .ci_workflow
        .as_ref()
        .expect("CI workflow must be loaded before asserting build artifact upload");
    let steps = workflow
        .get("jobs")
        .and_then(|jobs| jobs.get("build"))
        .and_then(|job| job.get("steps"))
        .and_then(Value::as_array)
        .expect("CI 'build' job must define a steps array");

    let has_checkout = steps.iter().any(|step| {
        step.get("uses")
            .and_then(Value::as_str)
            .is_some_and(|u| u.starts_with("actions/checkout@"))
    });
    assert!(
        has_checkout,
        "CI 'build' job must check out the repository with actions/checkout"
    );

    let has_build = steps.iter().any(|step| {
        step.get("run").and_then(Value::as_str).is_some_and(|cmd| {
            cmd.contains("cargo build --release --locked --bin car-show-register")
        })
    });
    assert!(
        has_build,
        "CI 'build' job must run 'cargo build --release --locked --bin car-show-register'"
    );

    let upload_step = steps
        .iter()
        .find(|step| {
            step.get("uses")
                .and_then(Value::as_str)
                .is_some_and(|u| u.starts_with("actions/upload-artifact@"))
        })
        .expect("CI 'build' job must upload the binary with actions/upload-artifact");

    let with_map = upload_step
        .get("with")
        .and_then(Value::as_object)
        .expect("CI 'build' job upload-artifact step must define a 'with' mapping");

    for key in ["name", "path"] {
        let value = with_map.get(key).and_then(Value::as_str).unwrap_or("");
        assert!(
            !value.trim().is_empty(),
            "CI 'build' job upload-artifact step must set non-empty 'with.{key}'"
        );
    }

    let if_missing = with_map
        .get("if-no-files-found")
        .and_then(Value::as_str)
        .unwrap_or("");
    assert_eq!(
        if_missing, "error",
        "Expected upload-artifact 'with.if-no-files-found' to be 'error', got '{if_missing}'"
    );
}
