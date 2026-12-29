use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::filter_helper::table_column_index;

fn is_col_active(app: &AppWorld, table: &str, column: &str) -> bool {
    let window = app.window();
    let idx = table_column_index(table, column);
    match (table, idx) {
        ("Owners", 1) => window.get_owners_filter_member_active(),
        ("Owners", 2) => window.get_owners_filter_phone_active(),
        ("Owners", 3) => window.get_owners_filter_email_active(),
        ("Owners", 5) => window.get_owners_filter_amt_due_active(),
        ("Vehicles", 1) => window.get_vehicles_filter_year_active(),
        ("Vehicles", 2) => window.get_vehicles_filter_make_active(),
        ("Vehicles", 3) => window.get_vehicles_filter_model_active(),
        ("Vehicles", 5) => window.get_vehicles_filter_featured_active(),
        ("Vehicles", 6) => window.get_vehicles_filter_member_active(),
        ("Vehicles", 7) => window.get_vehicles_filter_phone_active(),
        ("Vendors", 2) => window.get_vendors_filter_phone_active(),
        ("Vendors", 5) => window.get_vendors_filter_amt_due_active(),
        ("Shirts", 1) => window.get_tshirts_filter_phone_active(),
        ("Shirts", 8) => window.get_tshirts_filter_amt_due_active(),
        _ => panic!("column '{column}' on '{table}' is not filterable"),
    }
}

#[then("the \"{table}\" filter icon for \"{column}\" shall be inactive")]
fn flt_icon_inactive(app: &AppWorld, table: String, column: String) {
    assert!(
        !is_col_active(app, &table, &column),
        "expected filter icon for '{table}.{column}' to be inactive"
    );
}
