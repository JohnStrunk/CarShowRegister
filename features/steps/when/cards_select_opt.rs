use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::cards_helper::parse_card_selection;

#[when("the organizer selects card option \"{option}\"")]
fn cards_select_opt(app: &mut AppWorld, option: String) {
    let selection = parse_card_selection(&option);
    app.window().set_cards_selection_index(selection.index());
}
