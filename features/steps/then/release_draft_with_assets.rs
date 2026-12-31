use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("the draft release job shall create a draft release with assets and SHA-256 checksums")]
fn release_draft_with_assets(world: &RepoInfraWorld) {
    let workflow = world
        .release_workflow
        .as_ref()
        .expect("Release workflow must be loaded before asserting draft release job");

    let top_contents = workflow
        .get("permissions")
        .and_then(|perms| perms.get("contents"))
        .and_then(Value::as_str);
    assert_eq!(
        top_contents,
        Some("read"),
        "Release workflow top-level permissions.contents must be 'read'"
    );

    let draft_job = workflow
        .get("jobs")
        .and_then(|jobs| jobs.get("draft-release"))
        .expect("Release workflow must define a 'draft-release' job");

    let job_contents = draft_job
        .get("permissions")
        .and_then(|perms| perms.get("contents"))
        .and_then(Value::as_str);
    assert_eq!(
        job_contents,
        Some("write"),
        "Release 'draft-release' job permissions.contents must be 'write'"
    );

    let steps = draft_job
        .get("steps")
        .and_then(Value::as_array)
        .expect("Release 'draft-release' job must define steps");

    assert!(
        steps.iter().any(|step| {
            step.get("uses")
                .and_then(Value::as_str)
                .is_some_and(|u| u.starts_with("actions/download-artifact@"))
        }),
        "Draft release job must download built binaries with actions/download-artifact"
    );

    assert!(
        steps.iter().any(|step| {
            step.get("run")
                .and_then(Value::as_str)
                .is_some_and(|cmd| cmd.contains("sha256sum") && cmd.contains("SHA256SUMS.txt"))
        }),
        "Draft release job must generate SHA256SUMS.txt using sha256sum"
    );

    let release_script = steps
        .iter()
        .filter_map(|step| step.get("run").and_then(Value::as_str))
        .find(|cmd| cmd.contains("gh release create"))
        .expect("Draft release job must create release with 'gh release create'");
    assert!(
        release_script.contains("--draft"),
        "Draft release job must pass --draft to gh release create"
    );
    assert!(
        !release_script.contains("--draft=false"),
        "Draft release job must never publish a release with --draft=false"
    );
}
