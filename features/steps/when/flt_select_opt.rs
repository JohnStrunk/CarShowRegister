use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer selects filter option \"{option}\"")]
fn flt_select_opt(app: &mut AppWorld, option: String) {
    let window = app.window();
    match option.as_str() {
        "Yes" => window.invoke_filter_yes_no_selected(1),
        "No" => window.invoke_filter_yes_no_selected(2),
        "Owes money" => window.invoke_filter_amt_due_selected(1),
        "Needs refund" => window.invoke_filter_amt_due_selected(2),
        other => panic!("unknown filter option '{other}'"),
    }
}
