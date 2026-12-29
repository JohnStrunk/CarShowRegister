use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer deletes person {id:i64} from the active database and refreshes views")]
fn flt_del_person(app: &mut AppWorld, id: i64) {
    let sql = format!(
        "DELETE FROM vehicles WHERE person_id = {id}; \
         DELETE FROM vendor_booths WHERE person_id = {id}; \
         DELETE FROM tshirt_orders WHERE person_id = {id}; \
         DELETE FROM people WHERE id = {id};"
    );
    app.controller()
        .execute_sql(&sql)
        .expect("delete person from active db");
    let tab = app.window().get_active_tab_index();
    app.window().invoke_request_tab_switch(0);
    app.window().invoke_request_tab_switch(tab);
}
