use std::fs;

use rstest_bdd_macros::given;

use crate::steps::workflow_helper::get_repo_root;

#[given("the repository contains markdown documentation files")]
fn the_repository_contains_markdown_documentation_files() {
    let has_md = fs::read_dir(get_repo_root())
        .expect("Failed to read repository root")
        .filter_map(Result::ok)
        .any(|entry| entry.path().extension().is_some_and(|ext| ext == "md"));
    assert!(has_md, "No markdown files found in repository root");
}
