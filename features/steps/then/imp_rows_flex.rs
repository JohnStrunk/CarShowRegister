use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the parsed CSV import rows shall reflect the expected Member flags and normalized fields")]
fn imp_rows_flex(app: &AppWorld) {
    assert_eq!(app.imp_parsed_rows.len(), 5);
    let flags: Vec<bool> = app
        .imp_parsed_rows
        .iter()
        .map(|r| r.person.is_club_member)
        .collect();
    assert_eq!(flags, vec![true, true, true, false, false]);
    assert_eq!(
        app.imp_parsed_rows[0].person.phone.as_deref(),
        Some("3215550100")
    );
    assert_eq!(app.imp_parsed_rows[0].person.state, "FL");
    assert_eq!(app.imp_parsed_rows[2].person.state, "TX");
}
