use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then(
    "the Configuration show details shall be saved in the database and normalized to MM/DD/YYYY"
)]
fn cfg_show_details_saved(app: &AppWorld) {
    let window = app.window();
    assert_eq!(window.get_config_show_name().as_str(), "Spring Nationals");
    assert_eq!(window.get_config_start_date().as_str(), "06/05/2026");
    assert_eq!(window.get_config_end_date().as_str(), "06/07/2026");
    assert!(!window.get_has_unsaved_changes());

    let cfg = app
        .controller()
        .current_show_config()
        .expect("read saved show config");
    assert_eq!(cfg.info.show_name.as_deref(), Some("Spring Nationals"));
    assert_eq!(cfg.info.start_date.as_deref(), Some("2026-06-05"));
    assert_eq!(cfg.info.end_date.as_deref(), Some("2026-06-07"));
}
