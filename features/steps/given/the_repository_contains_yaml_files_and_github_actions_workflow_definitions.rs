use rstest_bdd_macros::given;

use crate::steps::workflow_helper::get_repo_root;

#[given("the repository contains YAML files and GitHub Actions workflow definitions")]
fn the_repository_contains_yaml_files_and_github_actions_workflow_definitions() {
    let workflows_dir = get_repo_root().join(".github").join("workflows");
    assert!(
        workflows_dir.is_dir(),
        "Workflows directory not found at {}",
        workflows_dir.display()
    );
}
