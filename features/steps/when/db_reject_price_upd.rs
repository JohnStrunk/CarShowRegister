use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the database rejects price updates via a SQLite trigger")]
fn db_reject_price_upd(app: &mut AppWorld) {
    app.controller()
        .execute_sql(
            "CREATE TRIGGER block_price_update BEFORE UPDATE ON show_settings \
             BEGIN SELECT RAISE(ABORT, 'simulated write failure'); END;",
        )
        .expect("failed to install test trigger");
}
