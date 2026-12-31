use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_import_helper::run_pass1_person_proptest;

#[when("Pass 1 reconciles matching people with blank optional fields and state names")]
fn imp_p1_prop(app: &mut AppWorld) {
    app.imp_prop_failures = run_pass1_person_proptest();
}
