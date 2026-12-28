use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer requests switching to tab index {index:i32}")]
fn req_tab_switch(app: &mut AppWorld, index: i32) {
    app.window().invoke_request_tab_switch(index);
}
