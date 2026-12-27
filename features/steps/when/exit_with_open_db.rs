use rstest_bdd_macros::when;
use slint::ComponentHandle;
use slint::platform::WindowEvent;

use crate::steps::app_world::AppWorld;

#[when("the application exits while the show database is open")]
fn exit_with_open_db(app: &mut AppWorld) {
    let db_path = app
        .controller()
        .active_database_path()
        .expect("expected an open show database before exiting");
    app.created_db_path = Some(db_path.into());
    app.controller()
        .set_user_version(99)
        .expect("immediate update on open database must succeed");
    app.window()
        .window()
        .dispatch_event(WindowEvent::CloseRequested);
    let controller = app.controller.take();
    let window = app.window.take();
    drop(controller);
    drop(window);
    app.exit_completed = app.exit_requested.get();
}
