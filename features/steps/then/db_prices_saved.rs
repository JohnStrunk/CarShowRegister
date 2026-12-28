use car_show_register::config_form::{ConfigField, parse_dollars_to_cents};
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::cfg_helper::{get_field_text, price_for_field};

#[then("the active show database prices shall match the saved Configuration values")]
fn db_prices_saved(app: &AppWorld) {
    let window = app.window();
    let db_prices = app
        .controller()
        .current_show_prices()
        .expect("failed to read active database prices");
    for field in ConfigField::ALL {
        let form_text = get_field_text(window, field);
        let form_cents = parse_dollars_to_cents(&form_text).unwrap_or_else(|e| {
            panic!(
                "invalid saved text '{form_text}' for {}: {e}",
                field.label()
            )
        });
        let db_cents = price_for_field(&db_prices, field);
        assert_eq!(
            db_cents,
            form_cents,
            "DB mismatch for '{}': form={form_cents} cents, db={db_cents} cents",
            field.label()
        );
    }
}
