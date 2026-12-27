use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("car numbers shall be sequential from 1 and never reused")]
fn car_nums_sequential(app: &mut AppWorld) {
    assert_eq!(app.car_numbers, vec![1, 2, 3]);
}
