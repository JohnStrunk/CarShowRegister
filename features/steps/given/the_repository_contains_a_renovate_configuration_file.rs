use rstest_bdd_macros::given;

use crate::steps::workflow_helper::get_repo_root;

#[given("the repository contains a Renovate configuration file")]
fn the_repository_contains_a_renovate_configuration_file() {
    let github_dir = get_repo_root().join(".github");
    assert!(
        github_dir.join("renovate.json5").exists() || github_dir.join("renovate.json").exists(),
        "Renovate configuration file not found under {}",
        github_dir.display()
    );
}
