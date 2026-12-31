use car_show_register::registration::list_people;
use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the committed database shall not contain the itemless new person")]
fn imp_no_ghost(app: &AppWorld) {
    let db_path = app.imp_db_path.as_ref().expect("db path");
    let db = ShowDatabase::open_existing(db_path).expect("open db");
    let regs = list_people(&db).expect("list");
    let _ = db.close();
    assert!(regs.is_empty());
    let summary = app.imp_summary.expect("summary");
    assert_eq!(summary.people_added, 0);
    assert_eq!(summary.people_skipped, 1);
}
