use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the browser shall have been asked to open \"{url}\"")]
fn url_opened_eq(app: &AppWorld, url: String) {
    let opened = app.dialogs.opened_urls.borrow();
    assert_eq!(
        opened.last().map(String::as_str),
        Some(url.as_str()),
        "expected last opened URL to be '{url}', got {:?}",
        *opened
    );
}
