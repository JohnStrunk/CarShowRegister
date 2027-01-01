use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::when;

use crate::steps::app_world::{AppWorld, click_element_center};

#[when("the organizer clicks the \"Import from CSV...\" button")]
fn click_csv_imp(app: &AppWorld) {
    let window = app.window();
    let btn = ElementHandle::find_by_accessible_label(window, "Import from CSV...")
        .next()
        .expect("expected 'Import from CSV...' button");
    click_element_center(window, &btn);
}
