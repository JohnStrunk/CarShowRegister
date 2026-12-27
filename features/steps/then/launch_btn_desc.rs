use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the launch window shall display the \"{label}\" button with a non-empty description")]
fn launch_btn_desc(app: &AppWorld, label: String) {
    let window = app.window();
    assert_eq!(
        window.get_active_view().as_str(),
        "launch",
        "expected active view 'launch' before asserting launch button '{label}'"
    );
    let btn = ElementHandle::find_by_accessible_label(window, &label).next();
    assert!(
        btn.is_some(),
        "expected rendered button with accessible label '{label}'"
    );

    let desc_label = format!("{label} description");
    let desc_el = ElementHandle::find_by_accessible_label(window, &desc_label).next();
    assert!(
        desc_el.is_some(),
        "expected rendered description element '{desc_label}'"
    );

    let description = match label.as_str() {
        "Open..." => window.get_open_button_description().to_string(),
        "New..." => window.get_new_button_description().to_string(),
        "Exit" => window.get_exit_button_description().to_string(),
        other => panic!("unexpected launch button label '{other}'"),
    };
    assert!(
        !description.trim().is_empty(),
        "expected non-empty description for '{label}' button"
    );
}
