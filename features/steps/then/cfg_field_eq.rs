use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::cfg_helper::{get_field_text, parse_field};

#[then("the Configuration field \"{field}\" shall equal \"{expected}\"")]
fn cfg_field_eq(app: &AppWorld, field: String, expected: String) {
    let field = parse_field(&field);
    let actual = get_field_text(app.window(), field);
    assert_eq!(
        actual,
        expected,
        "field '{}' expected '{expected}', got '{actual}'",
        field.label()
    );
}
