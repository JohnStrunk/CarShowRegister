use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the windshield card sequence shall be \"{expected}\"")]
fn cards_seq_eq(app: &AppWorld, expected: String) {
    let deck = app.last_cards.as_ref().expect("generated card deck");
    let actual = deck
        .cards
        .iter()
        .map(|card| {
            if card.is_blank {
                "blank".to_string()
            } else {
                card.car_number
                    .expect("vehicle card has car_number")
                    .to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(actual, expected);
}
