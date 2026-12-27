use rstest_bdd_macros::given;

use crate::steps::cargo_helper::cargo_config_path;

#[given("the repository contains a Cargo configuration file")]
fn the_repository_contains_a_cargo_configuration_file() {
    let path = cargo_config_path();
    assert!(
        path.exists(),
        "Cargo configuration file not found at {}",
        path.display()
    );
}
