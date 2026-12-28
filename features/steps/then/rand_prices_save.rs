use car_show_register::config_form::{ConfigField, format_cents};
use proptest::prelude::*;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::cfg_helper::price_for_field;

#[then("saving random valid ShowPrices through Configuration shall persist every price accurately")]
fn rand_prices_save(app: &AppWorld) {
    let mut runner = proptest::test_runner::TestRunner::new(proptest::test_runner::Config {
        cases: 30,
        ..proptest::test_runner::Config::default()
    });
    let strat = prop::array::uniform9(0i64..=1_000_000i64);
    let window = app.window();
    let controller = app.controller();
    runner
        .run(&strat, |values| {
            for (field, cents) in ConfigField::ALL.into_iter().zip(values.into_iter()) {
                window.invoke_config_field_edited(field.index(), format_cents(cents).into());
            }
            window.invoke_config_save_clicked();
            prop_assert!(!window.get_error_modal_visible());
            prop_assert!(!window.get_has_unsaved_changes());
            let persisted = controller
                .current_show_prices()
                .map_err(|e| TestCaseError::fail(format!("read failed: {e}")))?;
            for (field, expected) in ConfigField::ALL.into_iter().zip(values.into_iter()) {
                prop_assert_eq!(price_for_field(&persisted, field), expected);
            }
            Ok(())
        })
        .expect("random valid ShowPrices save property failed");
}
