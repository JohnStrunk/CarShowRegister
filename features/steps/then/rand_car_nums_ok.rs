use std::collections::BTreeSet;

use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every assigned car number shall remain unique and strictly increasing")]
fn rand_car_nums_ok(app: &mut AppWorld) {
    assert!(
        app.prop_failures.is_empty(),
        "vehicle prop failures: {:?}",
        app.prop_failures
    );
    let mut unique = BTreeSet::new();
    let mut prev = 0i64;
    for &num in &app.car_numbers {
        assert!(num > prev, "car number {num} must exceed previous {prev}");
        assert!(unique.insert(num), "duplicate car number {num}");
        prev = num;
    }
}
