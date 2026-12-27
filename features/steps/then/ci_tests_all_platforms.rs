use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

const REQUIRED_RUNNERS: [&str; 3] = ["windows-latest", "ubuntu-latest", "macos-15-intel"];

#[then("the CI test job shall target windows-latest, ubuntu-latest, and macos-15-intel")]
fn ci_tests_all_platforms(world: &RepoInfraWorld) {
    let workflow = world
        .ci_workflow
        .as_ref()
        .expect("CI workflow must be loaded before asserting test matrix");
    let os_values: Vec<&str> = workflow
        .get("jobs")
        .and_then(|jobs| jobs.get("test"))
        .and_then(|job| job.get("strategy"))
        .and_then(|strategy| strategy.get("matrix"))
        .and_then(|matrix| matrix.get("os"))
        .and_then(Value::as_array)
        .expect("CI 'test' job must define strategy.matrix.os array")
        .iter()
        .filter_map(Value::as_str)
        .collect();

    for runner in REQUIRED_RUNNERS {
        assert!(
            os_values.contains(&runner),
            "Expected CI 'test' job matrix.os to include '{runner}', found {os_values:?}"
        );
    }
}
