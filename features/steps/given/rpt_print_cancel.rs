use car_show_register::print_backend::PrintOutcome;
use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given("the native print dialog will be cancelled by the organizer")]
fn rpt_print_cancel(app: &mut AppWorld) {
    *app.dialogs.next_print_result.borrow_mut() = Ok(PrintOutcome::Cancelled);
}
