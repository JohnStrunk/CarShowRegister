use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::filter_helper::{table_column_index, table_tab_index};

#[then("the filter dropdown shall be visible for \"{table}\" column \"{column}\"")]
fn flt_dd_visible(app: &AppWorld, table: String, column: String) {
    let window = app.window();
    assert!(
        window.get_filter_popup_visible(),
        "expected filter dropdown to be visible"
    );
    assert_eq!(window.get_filter_popup_table(), table_tab_index(&table));
    assert_eq!(
        window.get_filter_popup_column(),
        table_column_index(&table, &column)
    );
}
