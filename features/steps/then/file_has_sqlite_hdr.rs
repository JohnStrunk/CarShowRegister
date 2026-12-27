use car_show_register::storage::SQLITE_HEADER;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the created file shall have a valid SQLite 3 header")]
fn file_has_sqlite_hdr(app: &AppWorld) {
    let path = app
        .created_db_path
        .as_ref()
        .expect("created database path must be recorded");
    let bytes = std::fs::read(path).expect("failed to read created database file");
    assert!(
        bytes.len() >= SQLITE_HEADER.len() && &bytes[..16] == SQLITE_HEADER,
        "expected SQLite 3 header in {}",
        path.display()
    );
}
