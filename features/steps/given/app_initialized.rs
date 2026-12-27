use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given("the Car Show Register application is initialized")]
fn app_initialized(app: &mut AppWorld) {
    app.init_app();
}
