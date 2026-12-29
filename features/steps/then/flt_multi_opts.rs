use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[then("the filter multi-select options shall be \"{expected}\"")]
fn flt_multi_opts(app: &AppWorld, expected: String) {
    let actual: Vec<String> = app
        .window()
        .get_filter_multi_options()
        .iter()
        .map(|opt| opt.label.to_string())
        .collect();
    let expected_vec: Vec<&str> = expected.split(',').map(str::trim).collect();
    assert_eq!(actual, expected_vec);
}
