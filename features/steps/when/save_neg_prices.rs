use rstest_bdd_macros::when;

use car_show_register::registration::{ShowPrices, TShirtSize, update_show_prices};

use crate::steps::app_world::AppWorld;

#[when("the organizer attempts to save negative show unit prices")]
fn save_neg_prices(app: &mut AppWorld) {
    let db = app.active_db.as_mut().expect("active_db must be open");
    let p1 = ShowPrices {
        member_vehicle_fee_cents: -1,
        ..ShowPrices::default()
    };
    let p2 = ShowPrices {
        non_member_vehicle_fee_cents: -100,
        ..ShowPrices::default()
    };
    let p3 = ShowPrices {
        booth_space_fee_cents: -50,
        ..ShowPrices::default()
    };
    let mut p4 = ShowPrices::default();
    p4.tshirt_prices.insert(TShirtSize::XXXL, -10);

    app.prop_failures.clear();
    app.check_count = 0;
    for (label, p) in [
        ("member fee", p1),
        ("non-member fee", p2),
        ("booth fee", p3),
        ("shirt fee", p4),
    ] {
        app.check_count += 1;
        if update_show_prices(db, &p).is_ok() {
            app.prop_failures
                .push(format!("{label} negative update unexpectedly succeeded"));
        }
    }
}
