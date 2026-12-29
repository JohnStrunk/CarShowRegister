use car_show_register::cards::{DO_NOT_JUDGE_TEXT, MEMBER_VEHICLE_TEXT};
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("windshield card {index:usize} shall have member markings {expected}")]
fn cards_mem_flags(app: &AppWorld, index: usize, expected: String) {
    let deck = app.last_cards.as_ref().expect("generated card deck");
    let card = deck
        .cards
        .get(index)
        .unwrap_or_else(|| panic!("missing windshield card at index {index}"));
    let expect_member = expected
        .parse::<bool>()
        .unwrap_or_else(|_| panic!("expected bool, got '{expected}'"));
    assert_eq!(card.show_member_text(), expect_member);
    if expect_member {
        assert_eq!(card.registration_box_note(), Some(DO_NOT_JUDGE_TEXT));
        assert_eq!(card.member_banner(), Some(MEMBER_VEHICLE_TEXT));
    } else {
        assert_eq!(card.registration_box_note(), None);
        assert_eq!(card.member_banner(), None);
    }
}
