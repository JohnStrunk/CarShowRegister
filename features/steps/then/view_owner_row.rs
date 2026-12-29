use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[allow(clippy::too_many_arguments)]
#[then(
    "Owners row {idx:usize} shall show \"{name}\", member {member}, phone \"{phone}\", email \"{email}\", cars \"{cars}\", amt due \"{amt_due}\", overpaid {overpaid}"
)]
fn view_owner_row(
    app: &AppWorld,
    idx: usize,
    name: String,
    member: String,
    phone: String,
    email: String,
    cars: String,
    amt_due: String,
    overpaid: String,
) {
    let row = app
        .window()
        .get_owners_rows()
        .row_data(idx)
        .unwrap_or_else(|| panic!("missing Owners row {idx}"));
    let expected_member = member.parse::<bool>().expect("invalid bool");
    let expected_overpaid = overpaid.parse::<bool>().expect("invalid overpaid bool");
    let expected_phone = if phone == "<blank>" {
        ""
    } else {
        phone.as_str()
    };
    let expected_email = if email == "<blank>" {
        ""
    } else {
        email.as_str()
    };
    assert_eq!(row.name.as_str(), name);
    assert_eq!(row.is_club_member, expected_member);
    assert_eq!(row.phone.as_str(), expected_phone);
    assert_eq!(row.email.as_str(), expected_email);
    assert_eq!(row.vehicle_numbers.as_str(), cars);
    assert_eq!(row.amt_due.as_str(), amt_due);
    assert_eq!(row.due_overpaid, expected_overpaid);
}
