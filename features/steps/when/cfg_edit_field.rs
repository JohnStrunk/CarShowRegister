use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::cfg_helper::parse_field;

#[when("the organizer edits \"{field}\" to \"{value}\"")]
fn cfg_edit_field(app: &mut AppWorld, field: String, value: String) {
    let field = parse_field(&field);
    app.window()
        .invoke_config_field_edited(field.index(), value.into());
}
