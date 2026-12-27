use regex::Regex;
use rstest_bdd_macros::then;

use crate::steps::world::RepoInfraWorld;

#[then("the path length check shall succeed")]
fn path_length_check_succeeds(world: &RepoInfraWorld) {
    let output = world
        .path_check_output
        .as_ref()
        .expect("Path length checker was not executed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "Expected exit code 0, got {:?}.\nstdout: {stdout}\nstderr: {stderr}",
        output.status.code(),
    );
    let re = Regex::new(r"OK: (\d+) file\(s\) checked").expect("valid regex");
    let count: usize = re
        .captures(&stdout)
        .unwrap_or_else(|| panic!("Expected 'OK: <N> file(s) checked' in stdout, got:\n{stdout}"))
        [1]
    .parse()
    .expect("valid checked count");
    assert!(count >= 1, "Expected at least 1 checked file, got {count}");
}
