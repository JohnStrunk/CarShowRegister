use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[allow(clippy::too_many_arguments)]
#[then(
    "People row {index:usize} shall show \"{name}\", member {member}, cars \"{cars}\", booths \"{booths}\", tshirts \"{tshirts}\", owed \"{owed}\", paid \"{paid}\", due \"{due}\", overpaid {overpaid}"
)]
fn people_row_matches(
    app: &AppWorld,
    index: usize,
    name: String,
    member: String,
    cars: String,
    booths: String,
    tshirts: String,
    owed: String,
    paid: String,
    due: String,
    overpaid: String,
) {
    let expected_member: bool = member.parse().expect("valid bool for member");
    let expected_overpaid: bool = overpaid.parse().expect("valid bool for overpaid");
    let row = app
        .window()
        .get_people_rows()
        .row_data(index)
        .unwrap_or_else(|| panic!("missing People table row {index}"));
    assert_eq!(row.name.as_str(), name, "row {index} name");
    assert_eq!(row.is_club_member, expected_member, "row {index} member");
    assert_eq!(row.cars.as_str(), cars, "row {index} cars");
    assert_eq!(row.booths.as_str(), booths, "row {index} booths");
    assert_eq!(row.tshirts.as_str(), tshirts, "row {index} tshirts");
    assert_eq!(row.owed.as_str(), owed, "row {index} owed");
    assert_eq!(row.paid.as_str(), paid, "row {index} paid");
    assert_eq!(row.due.as_str(), due, "row {index} due");
    assert_eq!(row.due_overpaid, expected_overpaid, "row {index} overpaid");
}
