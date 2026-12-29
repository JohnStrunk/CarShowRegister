use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[allow(clippy::too_many_arguments)]
#[then(
    "Vendors row {idx:usize} shall show name \"{name}\", company \"{company}\", phone \"{phone}\", spaces \"{spaces}\", desc \"{desc}\", amt due \"{amt_due}\", overpaid {overpaid}"
)]
fn view_vendor_row(
    app: &AppWorld,
    idx: usize,
    name: String,
    company: String,
    phone: String,
    spaces: String,
    desc: String,
    amt_due: String,
    overpaid: String,
) {
    let row = app
        .window()
        .get_vendors_rows()
        .row_data(idx)
        .unwrap_or_else(|| panic!("missing Vendors row {idx}"));
    let expected_company = if company == "<blank>" {
        ""
    } else {
        company.as_str()
    };
    let expected_phone = if phone == "<blank>" {
        ""
    } else {
        phone.as_str()
    };
    let expected_overpaid = overpaid.parse::<bool>().expect("invalid overpaid bool");
    assert_eq!(row.name.as_str(), name);
    assert_eq!(row.company.as_str(), expected_company);
    assert_eq!(row.phone.as_str(), expected_phone);
    assert_eq!(row.spaces.as_str(), spaces);
    assert_eq!(row.description.as_str(), desc);
    assert_eq!(row.amt_due.as_str(), amt_due);
    assert_eq!(row.due_overpaid, expected_overpaid);
}
