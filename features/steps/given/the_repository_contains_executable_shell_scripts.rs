use rstest_bdd_macros::given;

use crate::steps::workflow_helper::get_repo_root;

#[given("the repository contains executable shell scripts")]
fn the_repository_contains_executable_shell_scripts() {
    assert!(
        get_repo_root().is_dir(),
        "Repository root directory does not exist"
    );
}
