use std::cmp::Ordering;

use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, TestRunner};
use rstest_bdd_macros::when;

use car_show_register::people_table::{
    PeopleSortColumn, PeopleTableState, PersonRowData, SortDirection, cmp_text_ci, format_due_usd,
    format_usd,
};

use crate::steps::app_world::AppWorld;

fn make_row(
    id: i64,
    name: (String, String),
    is_club_member: bool,
    counts: (i64, i128, i128),
    money: (i64, i64),
) -> PersonRowData {
    let (first, last) = name;
    let (cars, booths, shirts) = counts;
    let (owed, paid) = money;
    let due = i128::from(owed) - i128::from(paid);
    PersonRowData {
        id,
        display_name: format!("{last}, {first}"),
        first_name: first,
        last_name: last,
        is_club_member,
        car_count: cars,
        booth_count: booths,
        tshirt_count: shirts,
        owed_cents: owed,
        paid_cents: paid,
        due_cents: due,
        owed_text: format_usd(owed),
        paid_text: format_usd(paid),
        due_text: format_due_usd(due),
        is_overpaid: due < 0,
    }
}

fn primary_cmp(col: PeopleSortColumn, a: &PersonRowData, b: &PersonRowData) -> Ordering {
    match col {
        PeopleSortColumn::Name => cmp_text_ci(&a.last_name, &b.last_name)
            .then_with(|| cmp_text_ci(&a.first_name, &b.first_name)),
        PeopleSortColumn::Member => b.is_club_member.cmp(&a.is_club_member),
        PeopleSortColumn::Cars => a.car_count.cmp(&b.car_count),
        PeopleSortColumn::Booths => a.booth_count.cmp(&b.booth_count),
        PeopleSortColumn::TShirts => a.tshirt_count.cmp(&b.tshirt_count),
        PeopleSortColumn::Owed => a.owed_cents.cmp(&b.owed_cents),
        PeopleSortColumn::Paid => a.paid_cents.cmp(&b.paid_cents),
        PeopleSortColumn::Due => a.due_cents.cmp(&b.due_cents),
    }
}

#[when("random people tables are sorted across all columns")]
fn people_prop_sort(app: &mut AppWorld) {
    app.check_count = 0;
    app.prop_failures.clear();

    let mut runner = TestRunner::new(Config::with_cases(32));
    let row_strat = (
        "[A-Za-z]{1,4}",
        "[A-Za-z]{1,4}",
        any::<bool>(),
        0i64..20,
        0i64..20,
        0i64..20,
        0i64..50_000,
        0i64..50_000,
    );
    let table_strat = proptest::collection::vec(row_strat, 0..12);

    for _ in 0..32 {
        let raw_rows = table_strat
            .new_tree(&mut runner)
            .expect("generate table")
            .current();
        let rows: Vec<PersonRowData> = raw_rows
            .into_iter()
            .enumerate()
            .map(|(i, (f, l, m, c, b, s, o, p))| {
                make_row(
                    i as i64 + 1,
                    (f, l),
                    m,
                    (c, i128::from(b), i128::from(s)),
                    (o, p),
                )
            })
            .collect();
        let mut expected_ids: Vec<i64> = rows.iter().map(|r| r.id).collect();
        expected_ids.sort();

        let mut state = PeopleTableState::default();
        state.set_rows(rows);

        for col in PeopleSortColumn::ALL {
            if col == PeopleSortColumn::Name {
                // Start Name test from another column so the first click selects Name ascending.
                state.click_header(PeopleSortColumn::Due);
            }
            for click in 0..2 {
                state.click_header(col);
                app.check_count += 1;
                let expected_dir = if click == 0 {
                    SortDirection::Ascending
                } else {
                    SortDirection::Descending
                };
                if state.sort_column() != col || state.sort_direction() != expected_dir {
                    app.prop_failures
                        .push(format!("sort state mismatch on {col:?}"));
                }
                let mut got_ids: Vec<i64> = state.rows().iter().map(|r| r.id).collect();
                got_ids.sort();
                if got_ids != expected_ids {
                    app.prop_failures
                        .push("sort dropped or duplicated rows".to_string());
                }
                for pair in state.rows().windows(2) {
                    let a = &pair[0];
                    let b = &pair[1];
                    let ord = primary_cmp(col, a, b);
                    let directed = match expected_dir {
                        SortDirection::Ascending => ord,
                        SortDirection::Descending => ord.reverse(),
                    };
                    let full = directed
                        .then_with(|| cmp_text_ci(&a.last_name, &b.last_name))
                        .then_with(|| cmp_text_ci(&a.first_name, &b.first_name))
                        .then_with(|| a.id.cmp(&b.id));
                    if full == Ordering::Greater {
                        app.prop_failures.push(format!(
                            "out of order pair on {col:?} {expected_dir:?}: id {} before id {}",
                            a.id, b.id
                        ));
                    }
                }
            }
            // Third click returns to ascending on the same column.
            state.click_header(col);
            if state.sort_direction() != SortDirection::Ascending {
                app.prop_failures
                    .push(format!("toggle symmetry broken on {col:?}"));
            }
        }
    }
}
