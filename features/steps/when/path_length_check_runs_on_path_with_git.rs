use std::fs;

use rstest_bdd_macros::when;

use crate::steps::path_length_helper::{build_relative_path, run_path_length_checker};
use crate::steps::world::RepoInfraWorld;

#[when(
    "the path length checker runs on a temporary repository containing a {length:usize}-character pathname and a long .git file"
)]
fn path_length_check_runs_on_path_with_git(world: &mut RepoInfraWorld, length: usize) {
    let rel_path = build_relative_path(length);
    let tmp = tempfile::tempdir().expect("Failed to create temporary directory");
    let target = tmp.path().join(&rel_path);
    fs::create_dir_all(target.parent().expect("fixture path must have parent"))
        .expect("Failed to create fixture parent directory");
    fs::write(&target, "fixture\n").expect("Failed to write fixture file");

    let git_file = tmp
        .path()
        .join(".git")
        .join("objects")
        .join("b".repeat(140));
    fs::create_dir_all(git_file.parent().expect(".git file must have parent"))
        .expect("Failed to create .git/objects fixture directory");
    fs::write(&git_file, "ignored\n").expect("Failed to write .git fixture file");

    world.path_check_output = Some(run_path_length_checker(tmp.path()));
    world.checked_offending_path = Some(rel_path);
}
