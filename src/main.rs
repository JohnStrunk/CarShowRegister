#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::rc::Rc;

use car_show_register::app::{AppWindow, wire_app};
use car_show_register::dialogs::NativeDialogs;
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    let window = AppWindow::new()?;
    let dialogs = Rc::new(NativeDialogs);
    let on_exit = Rc::new(|| {
        let _ = slint::quit_event_loop();
    });
    let _controller = wire_app(&window, dialogs, on_exit);
    window.run()
}
