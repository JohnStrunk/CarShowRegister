use car_show_register::config_form::{format_cents, parse_dollars_to_cents};
use proptest::prelude::*;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then(
    "random valid dollar inputs shall parse and normalize to exact whole-dollar or cent strings"
)]
fn rand_dollar_norm(_app: &AppWorld) {
    let mut runner = proptest::test_runner::TestRunner::new(proptest::test_runner::Config {
        cases: 200,
        ..proptest::test_runner::Config::default()
    });
    let strat = (0i64..=100_000_000i64, 0u8..=3u8);
    runner
        .run(&strat, |(cents, style)| {
            let dollars = cents / 100;
            let rem = cents % 100;
            let raw = match style {
                0 => format!("{dollars}.{rem:02}"),
                1 if rem % 10 == 0 => format!("{dollars}.{}", rem / 10),
                2 if rem == 0 => format!("{dollars}"),
                3 if dollars == 0 => format!(".{rem:02}"),
                _ => format!("  {dollars}.{rem:02}  "),
            };
            let parsed = parse_dollars_to_cents(&raw)
                .map_err(|e| TestCaseError::fail(format!("'{raw}' failed to parse: {e}")))?;
            prop_assert_eq!(parsed, cents);
            let formatted = format_cents(parsed);
            let expected = if rem == 0 {
                format!("{dollars}")
            } else {
                format!("{dollars}.{rem:02}")
            };
            prop_assert_eq!(formatted, expected);
            Ok(())
        })
        .expect("valid dollar normalization property failed");
}
