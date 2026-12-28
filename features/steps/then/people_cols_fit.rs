use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;
use slint::ComponentHandle;

use car_show_register::people_table::PeopleSortColumn;

use crate::steps::app_world::AppWorld;

#[then("all People table columns shall fit within the window without a horizontal scrollbar")]
fn people_cols_fit(app: &AppWorld) {
    let window = app.window();
    let win_width = window.window().size().width as f32;
    let mut prev_right = f32::NEG_INFINITY;
    for col in PeopleSortColumn::ALL {
        let el = ElementHandle::find_by_accessible_label(window, col.label())
            .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
            .unwrap_or_else(|| panic!("missing People table header '{}'", col.label()));
        let pos = el.absolute_position();
        let width = el.size().width;
        let right = pos.x + width;
        assert!(width > 0.0, "column '{}' has zero width", col.label());
        assert!(
            pos.x >= prev_right - 0.5,
            "column '{}' overlaps previous column (x={}, prev_right={})",
            col.label(),
            pos.x,
            prev_right
        );
        assert!(
            right <= win_width + 0.5,
            "column '{}' extends past window width (right={}, win_width={})",
            col.label(),
            right,
            win_width
        );
        prev_right = right;
    }
    if let Some(list_el) = ElementHandle::find_by_accessible_label(window, "People rows").next() {
        let list_right = list_el.absolute_position().x + list_el.size().width;
        assert!(
            list_right <= win_width + 0.5,
            "People rows list extends past window width (right={list_right}, win_width={win_width})"
        );
    }
}
