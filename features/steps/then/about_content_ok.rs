use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the About tab shall display the required metadata, legal notice, and GitHub links")]
fn about_content_ok(app: &AppWorld) {
    let window = app.window();
    assert_eq!(
        window.get_active_tab_index(),
        8,
        "expected About tab (index 8) to be selected"
    );

    let expected_version = format!("Version {}", env!("CARGO_PKG_VERSION"));
    assert_eq!(window.get_about_app_name().as_str(), "Car Show Register");
    assert_eq!(window.get_about_app_version().as_str(), expected_version);
    assert_eq!(
        window.get_about_copyright().as_str(),
        "Copyright © 2026-2027 John Strunk"
    );
    assert!(
        window
            .get_about_license_summary()
            .as_str()
            .contains("GNU Affero General Public License v3.0 (AGPL-3.0)")
    );
    assert!(
        window
            .get_about_warranty_notice()
            .as_str()
            .contains("ABSOLUTELY NO WARRANTY")
    );
    assert_eq!(
        window.get_about_releases_prompt().as_str(),
        "Looking for the latest version?"
    );
    assert_eq!(
        window.get_about_releases_link_label().as_str(),
        "Find the current and previous releases on GitHub"
    );
    assert_eq!(
        window.get_about_issues_prompt().as_str(),
        "Found a bug or need a new feature?"
    );
    assert_eq!(
        window.get_about_issues_link_label().as_str(),
        "Open an issue"
    );

    for label in [
        "Car Show Register",
        expected_version.as_str(),
        "Copyright © 2026-2027 John Strunk",
        "View License",
        "Looking for the latest version?",
        "Find the current and previous releases on GitHub",
        "Found a bug or need a new feature?",
        "Open an issue",
    ] {
        assert!(
            ElementHandle::find_by_accessible_label(window, label)
                .next()
                .is_some(),
            "expected rendered element with accessible label '{label}' on About tab"
        );
    }
}
