use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("the release workflow shall flag hyphenated tags as pre-releases")]
fn release_prerelease_flag(world: &RepoInfraWorld) {
    let workflow = world
        .release_workflow
        .as_ref()
        .expect("Release workflow must be loaded before asserting prerelease handling");
    let jobs = workflow
        .get("jobs")
        .and_then(Value::as_object)
        .expect("Release workflow must define a 'jobs' mapping");

    let validate_outputs = jobs
        .get("validate")
        .and_then(|job| job.get("outputs"))
        .and_then(Value::as_object)
        .expect("Release workflow 'validate' job must define outputs");
    assert!(
        validate_outputs.contains_key("prerelease"),
        "Release workflow 'validate' job must expose a 'prerelease' output"
    );

    let validate_script = jobs
        .get("validate")
        .and_then(|job| job.get("steps"))
        .and_then(Value::as_array)
        .and_then(|steps| {
            steps
                .iter()
                .filter_map(|step| step.get("run").and_then(Value::as_str))
                .find(|script| script.contains("prerelease="))
        })
        .expect("Validate job must compute prerelease flag");
    assert!(
        validate_script.contains("*-*") && validate_script.contains(r#"prerelease="true""#),
        "Validate job must set prerelease=true for hyphenated tags; got:\n{validate_script}"
    );

    let draft_script = jobs
        .get("draft-release")
        .and_then(|job| job.get("steps"))
        .and_then(Value::as_array)
        .and_then(|steps| {
            steps
                .iter()
                .filter_map(|step| step.get("run").and_then(Value::as_str))
                .find(|script| script.contains("gh release create"))
        })
        .expect("Draft release job must invoke gh release create");
    assert!(
        draft_script.contains("--prerelease")
            && draft_script.contains(r#""$PRERELEASE" == "true""#),
        "Draft release job must pass --prerelease conditionally; got:\n{draft_script}"
    );
}
