use car_show_register::config_form::parse_dollars_to_cents;
use proptest::prelude::*;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("random malformed monetary inputs shall be marked invalid")]
fn rand_bad_dollar(_app: &AppWorld) {
    let mut runner = proptest::test_runner::TestRunner::new(proptest::test_runner::Config {
        cases: 200,
        ..proptest::test_runner::Config::default()
    });
    let strat = prop_oneof![
        (1i64..=100_000i64, 0u8..=99u8).prop_map(|(d, c)| format!("-{d}.{c:02}")),
        (0u32..=10_000u32, 0u32..=999u32).prop_map(|(d, c)| format!("{d}.{c:03}")),
        (0u32..=10_000u32).prop_map(|d| format!("+{d}.00")),
        (0u32..=10_000u32).prop_map(|d| format!("${d}.00")),
        "[a-zA-Z]{1,8}".prop_map(|s| s),
        "\\s*".prop_map(|s| s),
        Just(".".to_string()),
        Just("1.2.3".to_string()),
        Just("1,000.00".to_string()),
    ];
    runner
        .run(&strat, |raw| {
            prop_assert!(
                parse_dollars_to_cents(&raw).is_err(),
                "expected malformed input '{raw}' to fail parsing"
            );
            Ok(())
        })
        .expect("malformed monetary input property failed");
}
