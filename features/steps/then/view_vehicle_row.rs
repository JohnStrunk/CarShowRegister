use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[allow(clippy::too_many_arguments)]
#[then(
    "Vehicles row {idx:usize} shall show number \"{num}\", featured {featured}, year \"{year}\", make \"{make}\", model \"{model}\", name \"{name}\", member {member}, phone \"{phone}\""
)]
fn view_vehicle_row(
    app: &AppWorld,
    idx: usize,
    num: String,
    featured: String,
    year: String,
    make: String,
    model: String,
    name: String,
    member: String,
    phone: String,
) {
    let row = app
        .window()
        .get_vehicles_rows()
        .row_data(idx)
        .unwrap_or_else(|| panic!("missing Vehicles row {idx}"));
    let expected_featured = featured.parse::<bool>().expect("invalid featured bool");
    let expected_member = member.parse::<bool>().expect("invalid member bool");
    let expected_phone = if phone == "<blank>" {
        ""
    } else {
        phone.as_str()
    };
    assert_eq!(row.car_number.as_str(), num);
    assert_eq!(row.is_featured, expected_featured);
    assert_eq!(row.year.as_str(), year);
    assert_eq!(row.make.as_str(), make);
    assert_eq!(row.model.as_str(), model);
    assert_eq!(row.name.as_str(), name);
    assert_eq!(row.is_club_member, expected_member);
    assert_eq!(row.phone.as_str(), expected_phone);
}
