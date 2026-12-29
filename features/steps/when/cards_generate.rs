use car_show_register::cards::build_windshield_cards;
use car_show_register::registration::{get_show_config, list_people};
use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::cards_helper::parse_card_selection;

#[when("windshield cards are generated for \"{option}\"")]
fn cards_generate(app: &mut AppWorld, option: String) {
    let selection = parse_card_selection(&option);
    let path = app.existing_file.as_ref().expect("seeded db path");
    let db = ShowDatabase::open_existing(path).expect("open seeded db");
    let cfg = get_show_config(&db).expect("load show config");
    let regs = list_people(&db).expect("list people");
    let _ = db.close();
    app.last_cards = Some(build_windshield_cards(&cfg, &regs, selection));
}
