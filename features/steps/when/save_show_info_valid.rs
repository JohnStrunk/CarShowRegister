use rstest_bdd_macros::when;

use car_show_register::registration::{ShowInfo, update_show_info};
use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;

#[when("the organizer updates show name and valid start and end dates and reopens")]
fn save_show_info_valid(app: &mut AppWorld) {
    let db = app.active_db.as_mut().expect("active_db must be open");
    let path = db.path().to_path_buf();
    update_show_info(
        db,
        &ShowInfo {
            show_name: Some("  Autumn Classic  ".to_string()),
            start_date: Some("2026-10-10".to_string()),
            end_date: Some("2026-10-12".to_string()),
        },
    )
    .expect("update_show_info");
    if let Some(old_db) = app.active_db.take() {
        old_db.close().expect("close db");
    }
    app.active_db = Some(ShowDatabase::open_existing(&path).expect("reopen db"));
}
