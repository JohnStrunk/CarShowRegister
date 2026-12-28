use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use rstest_bdd_macros::when;

use car_show_register::person_form::{
    DEFAULT_STATE_INDEX, PersonFormState, PersonTextField, US_STATES, is_valid_email, is_valid_zip,
    normalize_phone_display, state_code_for_index, state_index_for_stored,
};
use car_show_register::registration::{ShowPrices, TShirtSize};

use crate::steps::app_world::AppWorld;

#[when("random person form inputs are validated and calculated")]
fn pf_prop_run(app: &mut AppWorld) {
    let mut runner = TestRunner::new(Config::with_cases(64));
    let mut failures = Vec::new();

    // 1. Phone normalization accepts digits with dashes/parens/spaces/dots and produces XXX-XXX-XXXX.
    let phone_res = runner.run(
        &(
            any::<[u8; 10]>(),
            prop::sample::select(vec!["plain", "dash", "paren", "dot", "space"]),
        ),
        |(raw, style)| {
            let d: Vec<char> = raw.iter().map(|b| (b'0' + (b % 10)) as char).collect();
            let area: String = d[0..3].iter().collect();
            let mid: String = d[3..6].iter().collect();
            let end: String = d[6..10].iter().collect();
            let input = match style {
                "plain" => format!("{area}{mid}{end}"),
                "dash" => format!("{area}-{mid}-{end}"),
                "paren" => format!("({area}) {mid}-{end}"),
                "dot" => format!("{area}.{mid}.{end}"),
                _ => format!("  {area} {mid} {end}  "),
            };
            let expected = format!("{area}-{mid}-{end}");
            prop_assert_eq!(normalize_phone_display(&input).unwrap(), expected);
            Ok(())
        },
    );
    if let Err(err) = phone_res {
        failures.push(format!("phone normalization failed: {err}"));
    }

    // 2. State code/name round-trip across all 51 entries.
    for (idx, (name, code)) in US_STATES.iter().enumerate() {
        if state_code_for_index(idx) != Some(*code) {
            failures.push(format!("state code mismatch at {idx}"));
        }
        if state_index_for_stored(code) != Some(idx) {
            failures.push(format!("state code lookup mismatch for {code}"));
        }
        if state_index_for_stored(&code.to_ascii_lowercase()) != Some(idx) {
            failures.push(format!("lowercase state lookup mismatch for {code}"));
        }
        if state_index_for_stored(name) != Some(idx) {
            failures.push(format!("state name lookup mismatch for {name}"));
        }
    }
    if state_code_for_index(DEFAULT_STATE_INDEX) != Some("FL") {
        failures.push("default state must be Florida (FL)".to_string());
    }

    // 3. Valid ZIP (5-digit and ZIP+4) accepted; invalid lengths rejected.
    let zip_res = runner.run(
        &(0u32..=99999u32, prop::option::of(0u32..=9999u32)),
        |(main, plus4)| {
            let z = match plus4 {
                Some(ext) => format!("{main:05}-{ext:04}"),
                None => format!("{main:05}"),
            };
            let bad_zip = format!("{main:04}");
            prop_assert!(is_valid_zip(&z));
            prop_assert!(!is_valid_zip(&bad_zip[..4]));
            Ok(())
        },
    );
    if let Err(err) = zip_res {
        failures.push(format!("zip validation failed: {err}"));
    }

    // 4. Valid emails accepted; whitespace/missing '@' rejected.
    let email_res = runner.run(
        &("[a-zA-Z0-9]{1,8}", "[a-z]{1,8}", "[a-z]{2,4}"),
        |(local, host, tld)| {
            let email = format!("{local}@{host}.{tld}");
            let with_space = format!("{local} {host}.{tld}");
            let no_tld = format!("{local}@{host}");
            prop_assert!(is_valid_email(&email));
            prop_assert!(!is_valid_email(&with_space));
            prop_assert!(!is_valid_email(&no_tld));
            Ok(())
        },
    );
    if let Err(err) = email_res {
        failures.push(format!("email validation failed: {err}"));
    }

    // 5. Dynamic owed/due invariant: due == owed - paid, overpaid iff due < 0.
    let fee_res = runner.run(
        &(
            any::<bool>(),
            0usize..=5usize,
            0i64..=10000i64,
            0i64..=10000i64,
            0i64..=10000i64,
            0i64..=50000i64,
        ),
        |(is_member, vehicle_count, member_fee, non_member_fee, shirt_fee, paid_cents)| {
            let mut prices = ShowPrices {
                member_vehicle_fee_cents: member_fee,
                non_member_vehicle_fee_cents: non_member_fee,
                booth_space_fee_cents: 0,
                ..ShowPrices::default()
            };
            prices.tshirt_prices.insert(TShirtSize::M, shirt_fee);
            let mut form = PersonFormState::new_add(prices);
            form.set_club_member(is_member);
            for _ in 0..vehicle_count {
                form.add_vehicle();
            }
            form.set_tshirt_qty(1, "2".to_string()); // M
            let paid_str = format!("{}.{:02}", paid_cents / 100, paid_cents % 100);
            form.set_text_field(PersonTextField::FeesPaid, paid_str);
            let unit = if is_member {
                member_fee
            } else {
                non_member_fee
            };
            let expected_owed =
                i128::from(vehicle_count as u64) * i128::from(unit) + 2 * i128::from(shirt_fee);
            let expected_due = expected_owed - i128::from(paid_cents);
            prop_assert_eq!(form.owed_cents, expected_owed);
            prop_assert_eq!(form.due_cents, expected_due);
            prop_assert_eq!(form.is_overpaid, expected_due < 0);
            if expected_due < 0 {
                prop_assert!(form.due_text.starts_with("($") && form.due_text.ends_with(')'));
            } else {
                prop_assert!(form.due_text.starts_with('$'));
            }
            Ok(())
        },
    );
    if let Err(err) = fee_res {
        failures.push(format!("fee invariant failed: {err}"));
    }

    app.prop_failures = failures;
}
