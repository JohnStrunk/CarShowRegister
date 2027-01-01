use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the \"{table}\" totals row shall be hidden")]
fn tbl_totals_hidden(app: &AppWorld, table: String) {
    let window = app.window();
    let label = format!("{table} totals row");
    assert!(
        ElementHandle::find_by_accessible_label(window, &label)
            .next()
            .is_none(),
        "expected '{label}' to be hidden"
    );
}
