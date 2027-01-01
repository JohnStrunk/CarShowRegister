use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the parsed CSV import rows shall match the seeded vehicle records")]
fn imp_rows_seed(app: &AppWorld) {
    assert_eq!(app.imp_parsed_rows.len(), 4);
    assert_eq!(app.imp_parsed_rows[0].person.last_name, "Adams");
    assert_eq!(app.imp_parsed_rows[0].vehicle.model, "Mustang");
    assert_eq!(app.imp_parsed_rows[1].person.last_name, "adams");
    assert_eq!(app.imp_parsed_rows[1].vehicle.model, "Camaro \"SS\", Coupe");
    assert_eq!(app.imp_parsed_rows[2].person.state, "FL");
    assert_eq!(app.imp_parsed_rows[3].vehicle.model, "GTO");
}
