use car_show_register::config_form::format_cents;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::cfg_helper::{parse_field, price_for_field};

#[when("the organizer edits \"{field}\" back to its stored value")]
fn cfg_edit_back(app: &mut AppWorld, field: String) {
    let field = parse_field(&field);
    let baseline = app
        .expected_prices
        .as_ref()
        .expect("baseline prices must be seeded");
    let stored = format_cents(price_for_field(baseline, field));
    app.window()
        .invoke_config_field_edited(field.index(), stored.into());
}
