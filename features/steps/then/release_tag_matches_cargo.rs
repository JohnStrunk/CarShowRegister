use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("the release workflow shall validate the tag against strict SemVer and Cargo.toml")]
fn release_tag_matches_cargo(world: &RepoInfraWorld) {
    let workflow = world
        .release_workflow
        .as_ref()
        .expect("Release workflow must be loaded before asserting tag validation");
    let steps = workflow
        .get("jobs")
        .and_then(|jobs| jobs.get("validate"))
        .and_then(|job| job.get("steps"))
        .and_then(Value::as_array)
        .expect("Release workflow 'validate' job must define a steps array");

    let run_script = steps
        .iter()
        .filter_map(|step| step.get("run").and_then(Value::as_str))
        .find(|script| script.contains("Cargo.toml"))
        .expect("Release workflow 'validate' job must validate against Cargo.toml");

    assert!(
        run_script.contains("semver_re=")
            && run_script.contains("^v(0|[1-9][0-9]*)")
            && run_script.contains("(-[0-9A-Za-z.-]+)?$"),
        "Validate job must check strict SemVer tag regex; got:\n{run_script}"
    );
    assert!(
        run_script.contains("tomllib")
            && run_script.contains(r#"["package"]["version"]"#)
            && run_script.contains(r#""$cargo_version" != "$version""#),
        "Validate job must compare tag version against Cargo.toml [package] version; got:\n{run_script}"
    );
}
