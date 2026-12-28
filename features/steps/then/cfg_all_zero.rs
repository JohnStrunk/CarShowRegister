use car_show_register::config_form::ConfigField;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::cfg_helper::get_field_text;

#[then("the Configuration form shall display all nine prices as \"{expected}\"")]
fn cfg_all_zero(app: &AppWorld, expected: String) {
    let window = app.window();
    for field in ConfigField::ALL {
        let got = get_field_text(window, field);
        assert_eq!(
            got,
            expected,
            "field '{}' expected '{expected}', got '{got}'",
            field.label()
        );
    }
}
