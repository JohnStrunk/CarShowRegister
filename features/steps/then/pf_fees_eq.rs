use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the person dialog fees shall show owed \"{owed}\", due \"{due}\", overpaid {overpaid}")]
fn pf_fees_eq(app: &AppWorld, owed: String, due: String, overpaid: String) {
    let window = app.window();
    let expected_overpaid: bool = overpaid.parse().expect("valid bool for overpaid");
    assert_eq!(window.get_person_owed_text().as_str(), owed);
    assert_eq!(window.get_person_due_text().as_str(), due);
    assert_eq!(window.get_person_due_overpaid(), expected_overpaid);
}
