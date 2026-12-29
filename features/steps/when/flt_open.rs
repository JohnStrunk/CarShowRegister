use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::filter_helper::{table_column_index, table_tab_index};

#[when("the organizer opens the \"{table}\" filter for \"{column}\"")]
fn flt_open(app: &mut AppWorld, table: String, column: String) {
    let tab_idx = table_tab_index(&table);
    let col_idx = table_column_index(&table, &column);
    app.window()
        .invoke_filter_icon_clicked(tab_idx, col_idx, 100.0, 120.0, 100.0, 36.0);
}
