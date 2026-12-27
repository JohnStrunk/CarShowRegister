use rstest_bdd_macros::when;

use car_show_register::registration::{
    ShowPrices, TShirtSize, get_show_prices, update_show_prices,
};
use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;

#[when("the organizer updates show unit prices and reopens the database")]
fn update_prices_reopen(app: &mut AppWorld) {
    let mut prices = ShowPrices {
        member_vehicle_fee_cents: 1000,
        non_member_vehicle_fee_cents: 2500,
        booth_space_fee_cents: 5000,
        ..ShowPrices::default()
    };
    prices.tshirt_prices.insert(TShirtSize::S, 1500);
    prices.tshirt_prices.insert(TShirtSize::M, 1800);
    prices.tshirt_prices.insert(TShirtSize::L, 2000);
    prices.tshirt_prices.insert(TShirtSize::XL, 2200);
    prices.tshirt_prices.insert(TShirtSize::XXL, 2500);
    prices.tshirt_prices.insert(TShirtSize::XXXL, 2800);

    let db = app.active_db.take().expect("active_db must be open");
    let path = db.path().to_path_buf();
    let mut db = db;
    update_show_prices(&mut db, &prices).expect("update_show_prices should succeed");
    db.close().expect("close db");

    let reopened = ShowDatabase::open_existing(&path).expect("reopen db");
    let observed = get_show_prices(&reopened).expect("get_show_prices");
    app.expected_prices = Some(prices);
    app.observed_prices = Some(observed);
    app.active_db = Some(reopened);
}
