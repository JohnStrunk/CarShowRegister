use car_show_register::cards::render_cards_pdf;
use car_show_register::reports::PageSpec;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the windshield card PDF shall be US Letter landscape with {count:usize} pages")]
fn cards_layout_ok(app: &AppWorld, count: usize) {
    let deck = app.last_cards.as_ref().expect("generated card deck");
    assert_eq!(deck.page_spec, PageSpec::US_LETTER_LANDSCAPE);
    assert_eq!(deck.cards.len(), count);
    let pdf = render_cards_pdf(deck);
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.contains("/MediaBox [0 0 792.00 612.00]"));
    assert!(text.contains(&format!("/Count {count}")));
}
