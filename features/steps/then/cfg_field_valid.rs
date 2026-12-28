use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::cfg_helper::{get_field_invalid, parse_field};

#[then("the Configuration field \"{field}\" shall not be marked invalid")]
fn cfg_field_valid(app: &AppWorld, field: String) {
    let field = parse_field(&field);
    assert!(
        !get_field_invalid(app.window(), field),
        "expected '{}' not to be marked invalid",
        field.label()
    );
}
