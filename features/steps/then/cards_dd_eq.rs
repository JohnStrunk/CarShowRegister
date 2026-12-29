use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[then("the card selection dropdown shall show \"{option}\" with options \"{options}\"")]
fn cards_dd_eq(app: &AppWorld, option: String, options: String) {
    let window = app.window();
    let model = window.get_cards_selection_options();
    let actual: Vec<String> = (0..model.row_count())
        .map(|i| model.row_data(i).unwrap().to_string())
        .collect();
    let expected: Vec<String> = options.split(',').map(str::to_string).collect();
    assert_eq!(actual, expected, "card dropdown options mismatch");

    let idx = usize::try_from(window.get_cards_selection_index())
        .expect("cards_selection_index must be non-negative");
    assert_eq!(
        actual.get(idx).map(String::as_str),
        Some(option.as_str()),
        "expected selected option '{option}', got index {idx}"
    );
}
