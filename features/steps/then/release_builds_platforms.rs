use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("the release build job shall build and upload versioned binaries for enabled platforms")]
fn release_builds_platforms(world: &RepoInfraWorld) {
    let workflow = world
        .release_workflow
        .as_ref()
        .expect("Release workflow must be loaded before asserting build job");
    let build_job = workflow
        .get("jobs")
        .and_then(|jobs| jobs.get("build"))
        .expect("Release workflow must define a 'build' job");

    let includes = build_job
        .get("strategy")
        .and_then(|strategy| strategy.get("matrix"))
        .and_then(|matrix| matrix.get("include"))
        .and_then(Value::as_array)
        .expect("Release 'build' job must define strategy.matrix.include");

    let has_target = |os: &str, platform: &str, arch: &str, ext: &str| {
        includes.iter().any(|entry| {
            entry.get("os").and_then(Value::as_str) == Some(os)
                && entry.get("platform").and_then(Value::as_str) == Some(platform)
                && entry.get("arch").and_then(Value::as_str) == Some(arch)
                && entry.get("ext").and_then(Value::as_str) == Some(ext)
        })
    };
    assert!(
        has_target("windows-latest", "windows", "x86_64", ".exe"),
        "Release build matrix must include windows-latest (windows/x86_64/.exe)"
    );
    assert!(
        has_target("ubuntu-latest", "linux", "x86_64", ""),
        "Release build matrix must include ubuntu-latest (linux/x86_64)"
    );

    let steps = build_job
        .get("steps")
        .and_then(Value::as_array)
        .expect("Release 'build' job must define steps");
    assert!(
        steps.iter().any(|step| {
            step.get("run").and_then(Value::as_str).is_some_and(|cmd| {
                cmd.contains("cargo build --release --locked --bin car-show-register")
            })
        }),
        "Release 'build' job must build with 'cargo build --release --locked --bin car-show-register'"
    );
    assert!(
        steps.iter().any(|step| {
            step.get("run").and_then(Value::as_str).is_some_and(|cmd| {
                cmd.contains("car-show-register-${PLATFORM}-${ARCH}-${TAG}${EXT}")
            })
        }),
        "Release 'build' job must stage binary with platform, arch, and tag suffixes"
    );

    let upload_step = steps
        .iter()
        .find(|step| {
            step.get("uses")
                .and_then(Value::as_str)
                .is_some_and(|u| u.starts_with("actions/upload-artifact@"))
        })
        .expect("Release 'build' job must upload artifact with actions/upload-artifact");
    let if_missing = upload_step
        .get("with")
        .and_then(|with_map| with_map.get("if-no-files-found"))
        .and_then(Value::as_str)
        .unwrap_or("");
    assert_eq!(
        if_missing, "error",
        "Release upload-artifact must set if-no-files-found to 'error'"
    );
}
