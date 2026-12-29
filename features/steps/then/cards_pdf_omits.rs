use car_show_register::cards::render_cards_pdf;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the windshield card PDF shall not contain \"{needle}\"")]
fn cards_pdf_omits(app: &AppWorld, needle: String) {
    let deck = app.last_cards.as_ref().expect("generated card deck");
    let pdf = render_cards_pdf(deck);
    let text = String::from_utf8_lossy(&pdf);
    assert!(
        !text.contains(&needle),
        "expected windshield card PDF to omit '{needle}'"
    );
}
