use rstest_bdd_macros::then;

use car_show_register::registration::TShirtSize;

use crate::steps::app_world::AppWorld;

#[then("the person shall own the vehicle, both booths, and both shirt lines")]
fn person_owns_mixed(app: &mut AppWorld) {
    let reg = app.last_reg.as_ref().expect("last_reg must be set");
    assert_eq!(reg.vehicles.len(), 1);
    assert_eq!(reg.vendor_booths.len(), 2);
    assert_eq!(reg.tshirt_orders.len(), 2);
    assert_eq!(reg.tshirt_orders[0].size, TShirtSize::S);
    assert_eq!(reg.tshirt_orders[0].quantity, 1);
    assert_eq!(reg.tshirt_orders[1].size, TShirtSize::XXL);
    assert_eq!(reg.tshirt_orders[1].quantity, 2);
}
