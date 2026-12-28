use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[allow(clippy::too_many_arguments)]
#[then(
    "the person dialog shall show state \"{state}\", phone \"{phone}\", paid \"{paid}\", owed \"{owed}\", due \"{due}\", overpaid {overpaid}"
)]
fn pf_shows_details(
    app: &AppWorld,
    state: String,
    phone: String,
    paid: String,
    owed: String,
    due: String,
    overpaid: String,
) {
    let window = app.window();
    let expected_overpaid: bool = overpaid.parse().expect("valid bool for overpaid");
    let state_idx = window.get_person_state_index() as usize;
    let state_name = window
        .get_person_state_options()
        .row_data(state_idx)
        .expect("valid state index")
        .to_string();
    assert_eq!(state_name, state);
    assert_eq!(window.get_person_phone().as_str(), phone);
    assert_eq!(window.get_person_paid().as_str(), paid);
    assert_eq!(window.get_person_owed_text().as_str(), owed);
    assert_eq!(window.get_person_due_text().as_str(), due);
    assert_eq!(window.get_person_due_overpaid(), expected_overpaid);
}
