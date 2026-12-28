use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[then("T-Shirts row {idx:usize} shall show name \"{name}\", phone \"{phone}\", sizes \"{sizes}\"")]
fn view_tshirt_row(app: &AppWorld, idx: usize, name: String, phone: String, sizes: String) {
    let row = app
        .window()
        .get_tshirts_rows()
        .row_data(idx)
        .unwrap_or_else(|| panic!("missing T-Shirts row {idx}"));
    let expected: Vec<&str> = sizes.split(',').map(str::trim).collect();
    assert_eq!(expected.len(), 6, "expected 6 shirt sizes");
    let expected_phone = if phone == "<blank>" {
        ""
    } else {
        phone.as_str()
    };
    assert_eq!(row.name.as_str(), name);
    assert_eq!(row.phone.as_str(), expected_phone);
    assert_eq!(
        [
            row.s.as_str(),
            row.m.as_str(),
            row.l.as_str(),
            row.xl.as_str(),
            row.xxl.as_str(),
            row.xxxl.as_str(),
        ],
        [
            expected[0],
            expected[1],
            expected[2],
            expected[3],
            expected[4],
            expected[5],
        ]
    );
}
