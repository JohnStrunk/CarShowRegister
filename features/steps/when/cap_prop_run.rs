use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use rstest_bdd_macros::when;

use car_show_register::config_form::capitalize_words;

use crate::steps::app_world::AppWorld;

#[when("random strings are passed to word capitalization")]
fn cap_prop_run(app: &mut AppWorld) {
    let mut runner = TestRunner::new(Config::with_cases(128));
    let mut failures = Vec::new();

    let res = runner.run(&"[a-zA-Z0-9 \\-]{0,40}", |input| {
        let out = capitalize_words(&input);

        // Idempotence: applying capitalize_words twice yields the same string.
        prop_assert_eq!(capitalize_words(&out), out.clone());

        // Word-initial letters after start, whitespace, or hyphen are never lowercase,
        // and non-initial characters + already-uppercase characters are preserved exactly.
        let mut at_word_start = true;
        let mut out_chars = out.chars();
        for ch in input.chars() {
            if ch.is_whitespace() || ch == '-' {
                prop_assert_eq!(out_chars.next(), Some(ch));
                at_word_start = true;
            } else if at_word_start {
                if ch.is_lowercase() {
                    for expected in ch.to_uppercase() {
                        prop_assert_eq!(out_chars.next(), Some(expected));
                    }
                } else {
                    prop_assert_eq!(out_chars.next(), Some(ch));
                }
                at_word_start = false;
            } else {
                prop_assert_eq!(out_chars.next(), Some(ch));
            }
        }
        prop_assert_eq!(out_chars.next(), None);
        Ok(())
    });

    if let Err(err) = res {
        failures.push(format!("capitalize_words invariant failed: {err}"));
    }

    for (raw, expected) in [
        ("ford", "Ford"),
        ("bel air", "Bel Air"),
        ("bel-air", "Bel-Air"),
        ("f-150", "F-150"),
        ("BMW", "BMW"),
        ("McLaren", "McLaren"),
        ("CR-V", "CR-V"),
        ("acme auto-parts", "Acme Auto-Parts"),
    ] {
        let actual = capitalize_words(raw);
        if actual != expected {
            failures.push(format!(
                "capitalize_words({raw:?}) returned {actual:?}, expected {expected:?}"
            ));
        }
    }

    app.prop_failures = failures;
}
