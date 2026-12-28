use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the person dialog shall be visible in Edit mode for \"{display_name}\"")]
fn pf_edit_opened(app: &AppWorld, display_name: String) {
    let window = app.window();
    assert!(window.get_person_dialog_visible());
    assert_eq!(window.get_person_dialog_title().as_str(), "Edit Person");
    let actual = format!(
        "{}, {}",
        window.get_person_last_name(),
        window.get_person_first_name()
    );
    assert_eq!(actual, display_name);
}
