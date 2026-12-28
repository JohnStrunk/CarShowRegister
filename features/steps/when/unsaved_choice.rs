use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer chooses \"{choice}\" in the unsaved-changes modal")]
fn unsaved_choice(app: &mut AppWorld, choice: String) {
    match choice.as_str() {
        "Cancel" => app.window().invoke_unsaved_cancel_clicked(),
        "Save" => app.window().invoke_unsaved_save_clicked(),
        "Discard" => app.window().invoke_unsaved_discard_clicked(),
        other => panic!("unexpected unsaved-changes choice '{other}'"),
    }
}
