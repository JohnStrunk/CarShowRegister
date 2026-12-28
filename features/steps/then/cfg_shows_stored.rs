use car_show_register::config_form::{ConfigField, format_cents};
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::cfg_helper::{get_field_text, price_for_field};

#[then(
    "the Configuration form shall display all nine stored unit prices formatted as whole dollars or cents"
)]
fn cfg_shows_stored(app: &AppWorld) {
    let window = app.window();
    let expected = app
        .expected_prices
        .as_ref()
        .expect("baseline prices must be seeded");
    for field in ConfigField::ALL {
        let want = format_cents(price_for_field(expected, field));
        let got = get_field_text(window, field);
        assert_eq!(
            got,
            want,
            "field '{}' expected '{want}', got '{got}'",
            field.label()
        );
    }
}
