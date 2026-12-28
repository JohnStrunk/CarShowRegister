use car_show_register::app::AppWindow;
use car_show_register::config_form::ConfigField;
use car_show_register::registration::{ShowPrices, TShirtSize};

pub fn parse_field(label: &str) -> ConfigField {
    ConfigField::ALL
        .into_iter()
        .find(|f| f.label() == label)
        .unwrap_or_else(|| panic!("unknown Configuration field label '{label}'"))
}

pub fn get_field_text(window: &AppWindow, field: ConfigField) -> String {
    match field {
        ConfigField::MemberVehicle => window.get_config_member_fee().to_string(),
        ConfigField::NonMemberVehicle => window.get_config_non_member_fee().to_string(),
        ConfigField::BoothSpace => window.get_config_booth_fee().to_string(),
        ConfigField::TShirtS => window.get_config_tshirt_s().to_string(),
        ConfigField::TShirtM => window.get_config_tshirt_m().to_string(),
        ConfigField::TShirtL => window.get_config_tshirt_l().to_string(),
        ConfigField::TShirtXl => window.get_config_tshirt_xl().to_string(),
        ConfigField::TShirtXxl => window.get_config_tshirt_xxl().to_string(),
        ConfigField::TShirtXxxl => window.get_config_tshirt_xxxl().to_string(),
    }
}

pub fn get_field_invalid(window: &AppWindow, field: ConfigField) -> bool {
    match field {
        ConfigField::MemberVehicle => window.get_config_member_fee_invalid(),
        ConfigField::NonMemberVehicle => window.get_config_non_member_fee_invalid(),
        ConfigField::BoothSpace => window.get_config_booth_fee_invalid(),
        ConfigField::TShirtS => window.get_config_tshirt_s_invalid(),
        ConfigField::TShirtM => window.get_config_tshirt_m_invalid(),
        ConfigField::TShirtL => window.get_config_tshirt_l_invalid(),
        ConfigField::TShirtXl => window.get_config_tshirt_xl_invalid(),
        ConfigField::TShirtXxl => window.get_config_tshirt_xxl_invalid(),
        ConfigField::TShirtXxxl => window.get_config_tshirt_xxxl_invalid(),
    }
}

pub fn price_for_field(prices: &ShowPrices, field: ConfigField) -> i64 {
    match field {
        ConfigField::MemberVehicle => prices.member_vehicle_fee_cents,
        ConfigField::NonMemberVehicle => prices.non_member_vehicle_fee_cents,
        ConfigField::BoothSpace => prices.booth_space_fee_cents,
        ConfigField::TShirtS => prices.tshirt_prices[&TShirtSize::S],
        ConfigField::TShirtM => prices.tshirt_prices[&TShirtSize::M],
        ConfigField::TShirtL => prices.tshirt_prices[&TShirtSize::L],
        ConfigField::TShirtXl => prices.tshirt_prices[&TShirtSize::XL],
        ConfigField::TShirtXxl => prices.tshirt_prices[&TShirtSize::XXL],
        ConfigField::TShirtXxxl => prices.tshirt_prices[&TShirtSize::XXXL],
    }
}

pub fn is_button_enabled(window: &AppWindow, label: &str) -> bool {
    let el = i_slint_backend_testing::ElementHandle::find_by_accessible_label(window, label)
        .next()
        .unwrap_or_else(|| panic!("expected rendered button with accessible label '{label}'"));
    el.accessible_enabled()
        .unwrap_or_else(|| panic!("button '{label}' must expose accessible-enabled"))
}

pub fn seed_custom_prices() -> ShowPrices {
    let mut prices = ShowPrices {
        member_vehicle_fee_cents: 1500,
        non_member_vehicle_fee_cents: 2550,
        booth_space_fee_cents: 5000,
        ..ShowPrices::default()
    };
    prices.tshirt_prices.insert(TShirtSize::S, 1200);
    prices.tshirt_prices.insert(TShirtSize::M, 1350);
    prices.tshirt_prices.insert(TShirtSize::L, 1400);
    prices.tshirt_prices.insert(TShirtSize::XL, 1525);
    prices.tshirt_prices.insert(TShirtSize::XXL, 1800);
    prices.tshirt_prices.insert(TShirtSize::XXXL, 2000);
    prices
}

pub fn read_prices_from_path(path: &std::path::Path) -> ShowPrices {
    let db = car_show_register::storage::ShowDatabase::open_existing(path)
        .expect("failed to reopen show database to verify prices");
    let prices =
        car_show_register::registration::get_show_prices(&db).expect("failed to read show prices");
    db.close().expect("failed to close reader db");
    prices
}
