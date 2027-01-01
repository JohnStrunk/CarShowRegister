use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the \"{table}\" totals row shall be \"{expected}\"")]
fn tbl_totals_eq(app: &AppWorld, table: String, expected: String) {
    let window = app.window();
    let label = format!("{table} totals row");
    let el = ElementHandle::find_by_accessible_label(window, &label)
        .next()
        .unwrap_or_else(|| panic!("missing '{label}' element"));
    let actual = el
        .accessible_description()
        .map(|s| s.to_string())
        .unwrap_or_default();
    assert_eq!(actual, expected, "mismatch on '{label}'");
}
