use rstest_bdd_macros::given;

use crate::steps::workflow_helper::get_repo_root;

#[given("the repository contains a Mergify configuration file")]
fn the_repository_contains_a_mergify_configuration_file() {
    let path = get_repo_root().join(".github").join("mergify.yml");
    assert!(
        path.exists(),
        "Mergify configuration file not found at {}",
        path.display()
    );
}
