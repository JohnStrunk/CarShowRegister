use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::cfg_helper::{parse_field, price_for_field, read_prices_from_path};

#[then("the original database file \"{field}\" shall be {cents:i64} cents")]
fn orig_db_field_cents(app: &AppWorld, field: String, cents: i64) {
    let field = parse_field(&field);
    let path = app
        .existing_file
        .as_ref()
        .expect("existing database file path must be seeded");
    let actual = read_prices_from_path(path);
    let got = price_for_field(&actual, field);
    assert_eq!(
        got,
        cents,
        "expected '{}' in DB file to be {cents} cents, got {got}",
        field.label()
    );
}
