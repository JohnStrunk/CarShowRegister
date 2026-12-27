use std::fs;

use rstest_bdd_macros::given;

use crate::steps::workflow_helper::get_repo_root;

#[given("the repository working tree contains source files and documentation")]
fn the_repository_working_tree_contains_source_files_and_documentation() {
    let count = fs::read_dir(get_repo_root())
        .expect("Failed to read repository root")
        .count();
    assert!(count > 0, "Repository root is unexpectedly empty");
}
