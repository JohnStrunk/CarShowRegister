use rstest_bdd_macros::then;

use car_show_register::registration::get_show_info;

use crate::steps::app_world::AppWorld;

#[then("the persisted show name and ISO dates shall match")]
fn show_info_persisted(app: &mut AppWorld) {
    let db = app.active_db.as_ref().expect("active_db must be open");
    let info = get_show_info(db).expect("get_show_info");
    assert_eq!(info.show_name.as_deref(), Some("Autumn Classic"));
    assert_eq!(info.start_date.as_deref(), Some("2026-10-10"));
    assert_eq!(info.end_date.as_deref(), Some("2026-10-12"));
}
