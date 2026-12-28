use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, TestRunner};
use rstest_bdd_macros::when;

use car_show_register::people_table::{PersonRowData, format_due_usd, format_usd};
use car_show_register::registration::{
    Person, PersonRegistration, TShirtOrder, TShirtSize, Vehicle, VendorBooth,
};

use crate::steps::app_world::AppWorld;

#[when("random people rows are formatted and validated")]
fn people_prop_rows(app: &mut AppWorld) {
    app.check_count = 0;
    app.prop_failures.clear();

    // Check extreme i64::MIN boundary explicitly.
    if format_due_usd(i128::from(i64::MIN)) != "($92233720368547758.08)" {
        app.prop_failures.push(format!(
            "i64::MIN formatted as {}",
            format_due_usd(i128::from(i64::MIN))
        ));
    }

    let mut runner = TestRunner::new(Config::with_cases(64));
    let strategy = (
        "[A-Za-z]{1,8}",
        "[A-Za-z]{1,8}",
        any::<bool>(),
        0usize..5,
        proptest::collection::vec(1i64..20, 0..4),
        proptest::collection::vec(1i64..20, 0..4),
        0i64..500_000,
        0i64..500_000,
    );

    for _ in 0..64 {
        let (first, last, member, car_count, booth_qtys, shirt_qtys, owed, paid) = strategy
            .new_tree(&mut runner)
            .expect("generate row case")
            .current();
        let vehicles = (0..car_count)
            .map(|i| Vehicle {
                id: i as i64 + 1,
                person_id: 1,
                car_number: i as i64 + 1,
                year: 1970,
                make: "Ford".to_string(),
                model: "Model T".to_string(),
                is_featured: false,
            })
            .collect();
        let vendor_booths = booth_qtys
            .iter()
            .enumerate()
            .map(|(i, &qty)| VendorBooth {
                id: i as i64 + 1,
                person_id: 1,
                quantity: qty,
                company_name: None,
                description: "Goods".to_string(),
            })
            .collect();
        let tshirt_orders = shirt_qtys
            .iter()
            .enumerate()
            .map(|(i, &qty)| TShirtOrder {
                person_id: 1,
                size: TShirtSize::ALL[i % TShirtSize::ALL.len()],
                quantity: qty,
            })
            .collect();

        let reg = PersonRegistration {
            person: Person {
                id: 1,
                first_name: first.clone(),
                last_name: last.clone(),
                street_address: "1 Main St".to_string(),
                city: "Town".to_string(),
                state: "IL".to_string(),
                zip: "60000".to_string(),
                phone: Some("5550000000".to_string()),
                email: Some("a@b.c".to_string()),
                is_club_member: member,
                fees_paid_cents: paid,
            },
            vehicles,
            vendor_booths,
            tshirt_orders,
            fees_due_cents: owed,
            refund_due_cents: (paid - owed).max(0),
        };

        let row = PersonRowData::from_registration(&reg);
        app.check_count += 1;
        let expected_booths: i128 = booth_qtys.iter().map(|&q| i128::from(q)).sum();
        let expected_shirts: i128 = shirt_qtys.iter().map(|&q| i128::from(q)).sum();
        let expected_due = i128::from(owed) - i128::from(paid);

        if row.display_name != format!("{last}, {first}") {
            app.prop_failures.push("display_name mismatch".to_string());
        }
        if row.is_club_member != member {
            app.prop_failures.push("member mismatch".to_string());
        }
        if row.car_count != car_count as i64
            || row.booth_count != expected_booths
            || row.tshirt_count != expected_shirts
        {
            app.prop_failures.push("item count mismatch".to_string());
        }
        if row.owed_text != format_usd(owed) || row.paid_text != format_usd(paid) {
            app.prop_failures.push("usd format mismatch".to_string());
        }
        if row.is_overpaid != (expected_due < 0) {
            app.prop_failures.push("overpaid flag mismatch".to_string());
        }
        if expected_due < 0 {
            if !row.due_text.starts_with("($") || !row.due_text.ends_with(')') {
                app.prop_failures
                    .push(format!("expected parens for {}", row.due_text));
            }
        } else if !row.due_text.starts_with('$') || row.due_text.ends_with(')') {
            app.prop_failures
                .push(format!("unexpected format for {}", row.due_text));
        }
    }
}
