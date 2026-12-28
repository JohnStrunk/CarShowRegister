use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer sets show name and picks valid start and end dates")]
fn cfg_set_show_details(app: &mut AppWorld) {
    let window = app.window();
    window.invoke_config_show_name_edited("  Spring Nationals  ".into());

    // Enter start date via calendar date picker.
    window.invoke_config_start_date_edited("6/5/2026".into());
    window.invoke_config_start_date_blur();
    assert_eq!(window.get_config_start_date().as_str(), "06/05/2026");

    // Picking an end date before start date shows invalid state and rejects Save.
    window.invoke_config_end_date_edited("06/04/2026".into());
    assert!(window.get_config_end_date_invalid());
    window.invoke_config_save_clicked();
    assert!(window.get_error_modal_visible());
    window.invoke_error_modal_dismissed();

    // Now open the End Date calendar picker and pick June 7, 2026.
    window.invoke_config_pick_end_date();
    assert!(window.get_date_picker_visible());
    assert_eq!(window.get_date_picker_title().as_str(), "Select End Date");
    window.invoke_date_picker_day_clicked(2026, 6, 7);
    assert!(!window.get_date_picker_visible());
    assert!(!window.get_config_end_date_invalid());
    assert_eq!(window.get_config_end_date().as_str(), "06/07/2026");

    // Save the configuration.
    window.invoke_config_save_clicked();
    assert!(!window.get_error_modal_visible());
}
