use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the \"{table}\" totals row shall be pinned below the scrollable list")]
fn tbl_totals_pinned(app: &AppWorld, table: String) {
    let window = app.window();
    let list_label = format!("{table} rows");
    let totals_label = format!("{table} totals row");
    let list_el = ElementHandle::find_by_accessible_label(window, &list_label)
        .next()
        .unwrap_or_else(|| panic!("missing '{list_label}' element"));
    let totals_el = ElementHandle::find_by_accessible_label(window, &totals_label)
        .next()
        .unwrap_or_else(|| panic!("missing '{totals_label}' element"));

    let list_bottom = list_el.absolute_position().y + list_el.size().height;
    let totals_top = totals_el.absolute_position().y;
    assert!(
        totals_top >= list_bottom - 0.5,
        "expected '{totals_label}' (top={totals_top}) below '{list_label}' (bottom={list_bottom})"
    );
    assert!(
        (totals_el.size().width - list_el.size().width).abs() < 2.0,
        "expected '{totals_label}' width ({}) to match '{list_label}' width ({})",
        totals_el.size().width,
        list_el.size().width
    );
}
