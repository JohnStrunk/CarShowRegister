use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;
use crate::steps::cards_helper::seed_cards_no_featured_db;

#[given("a show database is seeded with no featured vehicles")]
fn cards_db_no_feat(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("cards-no-featured.sqlite");
    seed_cards_no_featured_db(&db_path);
    app.existing_file = Some(db_path);
}
