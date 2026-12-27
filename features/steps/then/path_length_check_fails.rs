use rstest_bdd_macros::then;

use crate::steps::world::RepoInfraWorld;

#[then("the path length check shall fail reporting length {length:usize} and limit {limit:usize}")]
fn path_length_check_fails(world: &RepoInfraWorld, length: usize, limit: usize) {
    let output = world
        .path_check_output
        .as_ref()
        .expect("Path length checker was not executed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        !output.status.success(),
        "Expected non-zero exit code for length {length} (limit {limit}), got 0.\nstdout: {stdout}"
    );
    let offending_path = world
        .checked_offending_path
        .as_deref()
        .expect("Expected offending path to be recorded");
    let expected = format!(
        "Path too long (actual: {length}, max: {limit}, limit: < {}): {offending_path}",
        u128::from(limit as u64) + 1
    );
    assert!(
        stderr.contains(&expected),
        "Expected stderr to contain '{expected}', got:\n{stderr}"
    );
}
