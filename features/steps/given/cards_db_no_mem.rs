use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;
use crate::steps::cards_helper::seed_cards_no_member_db;

#[given("a show database is seeded with no member vehicles")]
fn cards_db_no_mem(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("cards-no-member.sqlite");
    seed_cards_no_member_db(&db_path);
    app.existing_file = Some(db_path);
}
