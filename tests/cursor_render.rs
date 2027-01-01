mod common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Once;
use std::time::Duration;

use car_show_register::app::{AppWindow, wire_app};
use car_show_register::dialogs::{FileFilter, SystemDialogs};
use car_show_register::storage::ShowDatabase;
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use slint::ComponentHandle;
use slint::platform::software_renderer::{
    MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType,
};
use slint::platform::{Key, Platform, PointerEventButton, WindowAdapter, WindowEvent};
use tempfile::TempDir;

struct TestSoftwarePlatform {
    window: Rc<MinimalSoftwareWindow>,
    clock: Rc<Cell<Duration>>,
}

impl Platform for TestSoftwarePlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }

    fn duration_since_start(&self) -> Duration {
        self.clock.get()
    }
}

struct StubDialogs {
    open_path: RefCell<Option<std::path::PathBuf>>,
}

impl SystemDialogs for StubDialogs {
    fn open_sqlite_file(&self, _filters: &[FileFilter]) -> Option<std::path::PathBuf> {
        self.open_path.borrow_mut().take()
    }

    fn save_sqlite_file(&self, _filters: &[FileFilter]) -> Option<std::path::PathBuf> {
        None
    }

    fn open_csv_file(&self, _filters: &[FileFilter]) -> Option<std::path::PathBuf> {
        None
    }

    fn save_csv_file(
        &self,
        _filters: &[FileFilter],
        _default_file_name: &str,
    ) -> Option<std::path::PathBuf> {
        None
    }

    fn show_error(&self, _message: &str) {}

    fn print_report(
        &self,
        _report: &car_show_register::reports::PaginatedReport,
    ) -> Result<car_show_register::print_backend::PrintOutcome, String> {
        Ok(car_show_register::print_backend::PrintOutcome::Printed)
    }

    fn print_cards(
        &self,
        _deck: &car_show_register::cards::WindshieldCardDeck,
    ) -> Result<car_show_register::print_backend::PrintOutcome, String> {
        Ok(car_show_register::print_backend::PrintOutcome::Printed)
    }

    fn open_url(&self, _url: &str) -> Result<(), String> {
        Ok(())
    }
}

type SoftwarePlatformState = (Rc<MinimalSoftwareWindow>, Rc<Cell<Duration>>);

thread_local! {
    static PLATFORM_STATE: RefCell<Option<SoftwarePlatformState>> = const { RefCell::new(None) };
}
static INIT: Once = Once::new();

const WIN_W: usize = 960;
const WIN_H: usize = 960;

fn init_software_platform() -> SoftwarePlatformState {
    let mut created = None;
    INIT.call_once(|| {
        let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        win.set_size(slint::PhysicalSize::new(WIN_W as u32, WIN_H as u32));
        let clock = Rc::new(Cell::new(Duration::from_millis(0)));
        slint::platform::set_platform(Box::new(TestSoftwarePlatform {
            window: win.clone(),
            clock: clock.clone(),
        }))
        .expect("set software platform");
        created = Some((win, clock));
    });
    if let Some(pair) = created {
        PLATFORM_STATE.with(|s| *s.borrow_mut() = Some(pair.clone()));
        pair
    } else {
        PLATFORM_STATE.with(|s| s.borrow().clone().expect("software platform initialized"))
    }
}

fn render_pixels(win: &MinimalSoftwareWindow) -> Vec<PremultipliedRgbaColor> {
    let mut buf = vec![PremultipliedRgbaColor::default(); WIN_W * WIN_H];
    win.request_redraw();
    win.draw_if_needed(|renderer| {
        renderer.render(&mut buf, WIN_W);
    });
    buf
}

fn count_diff_pixels(
    a: &[PremultipliedRgbaColor],
    b: &[PremultipliedRgbaColor],
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> usize {
    let mut diffs = 0;
    for y in y0..y1.min(WIN_H) {
        for x in x0..x1.min(WIN_W) {
            let idx = y * WIN_W + x;
            if a[idx].red != b[idx].red
                || a[idx].green != b[idx].green
                || a[idx].blue != b[idx].blue
                || a[idx].alpha != b[idx].alpha
            {
                diffs += 1;
            }
        }
    }
    diffs
}

fn click_point(window: &AppWindow, x: f32, y: f32) {
    let position = slint::LogicalPosition::new(x, y);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position,
            button: PointerEventButton::Left,
        });
}

fn type_text(window: &AppWindow, text: &str) {
    for ch in text.chars() {
        let s: slint::SharedString = ch.to_string().into();
        window
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: s.clone() });
        window
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text: s });
    }
}

fn scroll_dialog_by(window: &AppWindow, delta_y: f32) {
    common::scroll_person_dialog_by(window, delta_y);
}

fn find_input_scrolling(window: &AppWindow, label: &str) -> ElementHandle {
    if window.get_person_dialog_visible() {
        return common::scroll_person_dialog_to_element(window, label, |h| {
            h.accessible_role() == Some(AccessibleRole::TextInput)
        });
    }
    ElementHandle::find_by_accessible_label(window, label)
        .find(|h| h.accessible_role() == Some(AccessibleRole::TextInput))
        .unwrap_or_else(|| panic!("missing text input '{label}'"))
}

fn input_rect_with_pad(
    window: &AppWindow,
    label: &str,
    pad: f32,
) -> (usize, usize, usize, usize, f32, f32, f32, f32) {
    let el = find_input_scrolling(window, label);
    let p = el.absolute_position();
    let s = el.size();
    let x0 = (p.x - pad).max(0.0) as usize;
    let y0 = (p.y - pad).max(0.0) as usize;
    let x1 = (p.x + s.width + pad).min(WIN_W as f32) as usize;
    let y1 = (p.y + s.height + pad).min(WIN_H as f32) as usize;
    (x0, y0, x1, y1, p.x, p.y, s.width, s.height)
}

fn focus_other_input(window: &AppWindow, other_label: &str) {
    let el = find_input_scrolling(window, other_label);
    let p = el.absolute_position();
    let s = el.size();
    click_point(window, p.x + s.width / 2.0, p.y + s.height / 2.0);
}

fn assert_cursor_visible(
    window: &AppWindow,
    sw_win: &MinimalSoftwareWindow,
    clock: &Cell<Duration>,
    label: &str,
    blur_target: &str,
    text: &str,
) {
    // Move focus to another input, set text to target value, and capture unfocused baseline.
    focus_other_input(window, blur_target);
    let (x0, y0, x1, y1, px, py, pw, ph) = input_rect_with_pad(window, label, 6.0);
    let unfocused = render_pixels(sw_win);

    // Focus the right-aligned input at blink start and move cursor to end (if non-empty).
    clock.set(Duration::from_millis(0));
    click_point(window, px + pw / 2.0, py + ph / 2.0);
    if !text.is_empty() {
        let end: slint::SharedString = Key::End.into();
        window
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: end.clone() });
        window
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text: end });
    }
    slint::platform::update_timers_and_animations();
    let with_cursor = render_pixels(sw_win);

    let diffs = count_diff_pixels(&unfocused, &with_cursor, x0, y0, x1, y1);
    assert!(
        diffs >= 8,
        "expected visible cursor pixels inside right-aligned input '{label}' (text={text:?}), found only {diffs} differing pixels in [{x0}..{x1}, {y0}..{y1}]"
    );

    // Also verify typing interactively keeps the end-of-line cursor visible.
    if !text.is_empty() {
        focus_other_input(window, blur_target);
        let typed_unfocused = render_pixels(sw_win);
        clock.set(Duration::from_millis(0));
        click_point(window, px + pw / 2.0, py + ph / 2.0);
        // Replace with same text via backspace + retype to test live typing end-of-line cursor.
        let bs: slint::SharedString = Key::Backspace.into();
        for _ in 0..text.len() {
            window
                .window()
                .dispatch_event(WindowEvent::KeyPressed { text: bs.clone() });
            window
                .window()
                .dispatch_event(WindowEvent::KeyReleased { text: bs.clone() });
        }
        type_text(window, text);
        slint::platform::update_timers_and_animations();
        let typed_with_cursor = render_pixels(sw_win);
        let typed_diffs = count_diff_pixels(&typed_unfocused, &typed_with_cursor, x0, y0, x1, y1);
        assert!(
            typed_diffs >= 8,
            "expected visible cursor pixels after typing '{text}' into '{label}', found only {typed_diffs} differing pixels"
        );
    }
}

#[test]
fn right_aligned_inputs_render_visible_cursor_when_empty_and_at_end() {
    let (sw_win, clock) = init_software_platform();
    let temp = TempDir::new().expect("temp dir");
    let db_path = temp.path().join("cursor-render.sqlite");
    ShowDatabase::create_new(&db_path)
        .expect("create db")
        .close()
        .expect("close db");

    let window = AppWindow::new().expect("create window");
    let dialogs = Rc::new(StubDialogs {
        open_path: RefCell::new(Some(db_path)),
    });
    let _controller = wire_app(&window, dialogs, Rc::new(|| {}));

    window.invoke_open_clicked();
    window.set_config_member_fee("".into());
    slint::platform::update_timers_and_animations();
    assert_cursor_visible(
        &window,
        &sw_win,
        &clock,
        "Member Vehicle Fee",
        "Show Name",
        "",
    );

    window.set_config_member_fee("25".into());
    slint::platform::update_timers_and_animations();
    assert_cursor_visible(
        &window,
        &sw_win,
        &clock,
        "Member Vehicle Fee",
        "Show Name",
        "25",
    );

    window.invoke_config_reset_clicked();
    window.invoke_request_tab_switch(1);
    window.invoke_add_person_clicked();
    let _ = render_pixels(&sw_win);
    scroll_dialog_by(&window, -400.0);
    window.set_person_tshirt_s("".into());
    slint::platform::update_timers_and_animations();
    assert_cursor_visible(
        &window,
        &sw_win,
        &clock,
        "Shirt S Quantity",
        "Shirt M Quantity",
        "",
    );

    window.set_person_tshirt_s("3".into());
    slint::platform::update_timers_and_animations();
    assert_cursor_visible(
        &window,
        &sw_win,
        &clock,
        "Shirt S Quantity",
        "Shirt M Quantity",
        "3",
    );
}
