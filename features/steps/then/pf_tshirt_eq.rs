use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("t-shirt size {idx:i32} shall be blank")]
fn pf_tshirt_eq(app: &AppWorld, idx: i32) {
    let window = app.window();
    let got = match idx {
        0 => window.get_person_tshirt_s(),
        1 => window.get_person_tshirt_m(),
        2 => window.get_person_tshirt_l(),
        3 => window.get_person_tshirt_xl(),
        4 => window.get_person_tshirt_xxl(),
        5 => window.get_person_tshirt_xxxl(),
        other => panic!("unexpected t-shirt size index {other}"),
    };
    assert!(
        got.is_empty(),
        "expected t-shirt size {idx} to be blank, got '{}'",
        got.as_str()
    );
}
