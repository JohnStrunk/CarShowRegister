use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer blurs capitalized person, vehicle, and booth fields")]
fn pf_blur_cap_fields(app: &AppWorld) {
    let window = app.window();
    for (idx, val) in [
        (0, "mary jane"),
        (1, "van der berg"),
        (2, "123 oak st"),
        (3, "palm springs"),
    ] {
        window.invoke_person_text_edited(idx, val.into());
        window.invoke_person_text_blur(idx);
    }
    window.invoke_person_add_vehicle();
    window.invoke_person_vehicle_edited(0, 1, "ford".into());
    window.invoke_person_vehicle_blur(0, 1);
    window.invoke_person_vehicle_edited(0, 2, "GT40 coupe".into());
    window.invoke_person_vehicle_blur(0, 2);

    window.invoke_person_add_booth();
    window.invoke_person_booth_edited(0, 1, "acme auto parts".into());
    window.invoke_person_booth_blur(0, 1);
}
