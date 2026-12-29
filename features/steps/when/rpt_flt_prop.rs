use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, TestRunner};
use rstest_bdd_macros::when;

use car_show_register::reports::{
    ColumnSpec, FILTER_BLOCK_PADDING_BOTTOM_PT, PageSpec, ReportKind, ReportTable, TextAlign,
    paginate_report,
};

use crate::steps::app_world::AppWorld;

#[when("filtered report pagination is property-tested across random filter summaries")]
fn rpt_flt_prop(app: &mut AppWorld) {
    app.check_count = 0;
    app.prop_failures.clear();

    let mut runner = TestRunner::new(Config::with_cases(24));
    let summary_strat = proptest::option::of("[A-Za-z0-9,:; –-]{5,180}");
    let row_count_strat = 1usize..90;

    for _ in 0..24 {
        let summary = summary_strat
            .new_tree(&mut runner)
            .expect("summary")
            .current();
        let row_count = row_count_strat
            .new_tree(&mut runner)
            .expect("row count")
            .current();

        let table = ReportTable {
            kind: ReportKind::RegisteredVehicles,
            title: "Registered Vehicles".to_string(),
            sort: ReportKind::RegisteredVehicles.default_sort(),
            columns: vec![
                ColumnSpec {
                    label: "Car Number",
                    width_pt: 80.0,
                    align: TextAlign::Right,
                },
                ColumnSpec {
                    label: "Make",
                    width_pt: 220.0,
                    align: TextAlign::Left,
                },
                ColumnSpec {
                    label: "Model",
                    width_pt: 240.0,
                    align: TextAlign::Left,
                },
            ],
            rows: (1..=row_count)
                .map(|i| vec![i.to_string(), "Ford".to_string(), "Mustang".to_string()])
                .collect(),
            totals_row: vec![format!("Total ({row_count})"), String::new(), String::new()],
            footer_left: "Show".to_string(),
            footer_right: "05/15/2026 9:05 AM".to_string(),
            filter_summary: summary.clone(),
        };

        let paginated = paginate_report(&table, PageSpec::US_LETTER_PORTRAIT);
        for page in &paginated.pages {
            match &summary {
                Some(text) if !text.trim().is_empty() => {
                    if page.filter_lines.is_empty() {
                        app.prop_failures
                            .push("missing filter_lines on page".to_string());
                    }
                    if page.filter_block_height_pt <= FILTER_BLOCK_PADDING_BOTTOM_PT {
                        app.prop_failures
                            .push("filter_block_height_pt too small".to_string());
                    }
                }
                _ => {
                    if !page.filter_lines.is_empty() || page.filter_block_height_pt != 0.0 {
                        app.prop_failures
                            .push("unexpected filter header on unfiltered page".to_string());
                    }
                }
            }
        }
        let body_count: usize = paginated
            .pages
            .iter()
            .flat_map(|p| p.rows.iter())
            .filter(|r| !r.is_totals)
            .count();
        if body_count != row_count {
            app.prop_failures.push(format!(
                "body row count mismatch: expected {row_count}, got {body_count}"
            ));
        }

        app.check_count += 1;
    }
}
