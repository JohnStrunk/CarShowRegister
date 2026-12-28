use rstest_bdd_macros::when;

use car_show_register::registration::{ShowInfo, update_show_info};

use crate::steps::app_world::AppWorld;

#[when("the organizer submits invalid show date ranges or malformed dates")]
fn save_show_info_bad(app: &mut AppWorld) {
    let db = app.active_db.as_mut().expect("active_db must be open");
    let cases = [
        (
            "end before start",
            ShowInfo {
                show_name: Some("Bad".into()),
                start_date: Some("2026-10-12".into()),
                end_date: Some("2026-10-10".into()),
            },
        ),
        (
            "start without end",
            ShowInfo {
                show_name: None,
                start_date: Some("2026-10-10".into()),
                end_date: None,
            },
        ),
        (
            "end without start",
            ShowInfo {
                show_name: None,
                start_date: None,
                end_date: Some("2026-10-10".into()),
            },
        ),
        (
            "non-leap Feb 29",
            ShowInfo {
                show_name: None,
                start_date: Some("2026-02-29".into()),
                end_date: Some("2026-03-01".into()),
            },
        ),
        (
            "US format passed to ISO API",
            ShowInfo {
                show_name: None,
                start_date: Some("10/10/2026".into()),
                end_date: Some("10/11/2026".into()),
            },
        ),
    ];

    app.prop_failures.clear();
    app.check_count = 0;
    for (label, info) in cases {
        app.check_count += 1;
        if update_show_info(db, &info).is_ok() {
            app.prop_failures
                .push(format!("{label} unexpectedly succeeded"));
        }
    }
}
