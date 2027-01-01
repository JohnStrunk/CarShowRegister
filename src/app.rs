use std::cell::RefCell;
use std::rc::Rc;

use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::cards::{CardSelection, build_windshield_cards};
use crate::config_form::{ConfigField, ConfigFormState, DatePickerState, DatePickerTarget};
use crate::csv_export::{
    DEFAULT_VEHICLES_CSV_FILENAME, count_registered_vehicles, write_vehicles_csv_file,
};
use crate::csv_import::{
    ConflictPresentation, ConflictResolution, CsvImportError, CsvImportSession, commit_csv_import,
    read_vehicles_csv_file,
};
use crate::date_util::{CalendarDate, today_utc};
use crate::dialogs::{
    ISSUES_URL, RELEASES_URL, SystemDialogs, csv_file_filters, database_file_filters,
};
use crate::people_table::{PeopleSortColumn, PeopleTableState, PersonRowData};
use crate::person_form::{
    BoothField, PersonFormState, PersonTextField, ValidatedPersonSave, VehicleField,
    state_index_for_first_letter, state_names,
};
use crate::registration::{
    PersonRegistration, RegistrationError, ShowConfig, ShowPrices, create_person_with_paid,
    delete_person, get_next_car_number, get_person, get_show_config, get_show_prices, list_people,
    save_person_registration, update_show_config,
};
use crate::reports::{
    LocalDateTime, PageSpec, ReportFilter, ReportKind, ReportSort,
    build_report_table_sorted_filtered, paginate_report,
};
use crate::storage::{ShowDatabase, StorageError};
use crate::view_tables::{
    AmtDueFilter, OwnerRowData, OwnersSortColumn, OwnersTableState, TShirtRowData,
    TShirtsSortColumn, TShirtsTableState, VehicleRowData, VehiclesSortColumn, VehiclesTableState,
    VendorRowData, VendorsSortColumn, VendorsTableState, YesNoFilter, parse_year_bound,
    sanitize_year_input,
};

#[derive(Debug, Default)]
struct TableStates {
    people: PeopleTableState,
    owners: OwnersTableState,
    vehicles: VehiclesTableState,
    vendors: VendorsTableState,
    tshirts: TShirtsTableState,
}

impl TableStates {
    fn reset(&mut self) {
        self.people.reset();
        self.owners.reset();
        self.vehicles.reset();
        self.vendors.reset();
        self.tshirts.reset();
    }

    fn set_from_registrations(&mut self, regs: &[PersonRegistration]) {
        self.people
            .set_rows(regs.iter().map(PersonRowData::from_registration).collect());
        self.owners.set_rows(OwnerRowData::from_registrations(regs));
        self.vehicles
            .set_rows(VehicleRowData::from_registrations(regs));
        self.vendors
            .set_rows(VendorRowData::from_registrations(regs));
        self.tshirts
            .set_rows(TShirtRowData::from_registrations(regs));
    }
}

slint::include_modules!();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingLeaveAction {
    CloseDatabase,
    SwitchTab(i32),
    Exit,
}

/// Application controller holding the active show database handle.
pub struct AppController {
    active_db: Rc<RefCell<Option<ShowDatabase>>>,
}

impl AppController {
    /// Returns true if a show database is currently open.
    pub fn has_active_database(&self) -> bool {
        self.active_db.borrow().is_some()
    }

    /// Returns the active show database path if one is open.
    pub fn active_database_path(&self) -> Option<String> {
        self.active_db
            .borrow()
            .as_ref()
            .map(|db| db.path().display().to_string())
    }

    /// Reads the current show unit prices from the active database.
    pub fn current_show_prices(&self) -> Result<ShowPrices, RegistrationError> {
        let borrow = self.active_db.borrow();
        let db = borrow.as_ref().ok_or(StorageError::NoActiveDatabase)?;
        get_show_prices(db)
    }

    /// Reads the complete show configuration (metadata and unit prices) from the active database.
    pub fn current_show_config(&self) -> Result<ShowConfig, RegistrationError> {
        let borrow = self.active_db.borrow();
        let db = borrow.as_ref().ok_or(StorageError::NoActiveDatabase)?;
        get_show_config(db)
    }

    /// Updates the active show database `user_version` immediately on disk.
    pub fn set_user_version(&self, version: i64) -> Result<(), StorageError> {
        let borrow = self.active_db.borrow();
        let db = borrow.as_ref().ok_or(StorageError::NoActiveDatabase)?;
        db.set_user_version(version)
    }

    /// Executes a SQL batch on the active show database.
    pub fn execute_sql(&self, sql: &str) -> Result<(), StorageError> {
        let borrow = self.active_db.borrow();
        let db = borrow.as_ref().ok_or(StorageError::NoActiveDatabase)?;
        db.connection().execute_batch(sql)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveFilterPopup {
    Owners(OwnersSortColumn),
    Vehicles(VehiclesSortColumn),
    Vendors(VendorsSortColumn),
    Shirts(TShirtsSortColumn),
}

impl ActiveFilterPopup {
    fn from_indices(table_index: i32, column_index: i32) -> Option<Self> {
        match table_index {
            0 => OwnersSortColumn::from_index(column_index)
                .filter(|c| c.is_filterable())
                .map(Self::Owners),
            1 => VehiclesSortColumn::from_index(column_index)
                .filter(|c| c.is_filterable())
                .map(Self::Vehicles),
            2 => VendorsSortColumn::from_index(column_index)
                .filter(|c| c.is_filterable())
                .map(Self::Vendors),
            3 => TShirtsSortColumn::from_index(column_index)
                .filter(|c| c.is_filterable())
                .map(Self::Shirts),
            _ => None,
        }
    }

    const fn table_index(self) -> i32 {
        match self {
            Self::Owners(_) => 0,
            Self::Vehicles(_) => 1,
            Self::Vendors(_) => 2,
            Self::Shirts(_) => 3,
        }
    }

    const fn column_index(self) -> i32 {
        match self {
            Self::Owners(c) => c.index(),
            Self::Vehicles(c) => c.index(),
            Self::Vendors(c) => c.index(),
            Self::Shirts(c) => c.index(),
        }
    }

    const fn title(self) -> &'static str {
        match self {
            Self::Owners(c) => c.label(),
            Self::Vehicles(c) => c.label(),
            Self::Vendors(c) => c.label(),
            Self::Shirts(c) => c.label(),
        }
    }

    const fn mode(self) -> i32 {
        match self {
            Self::Owners(OwnersSortColumn::AmtDue)
            | Self::Vendors(VendorsSortColumn::AmtDue)
            | Self::Shirts(TShirtsSortColumn::AmtDue) => 1,
            Self::Vehicles(VehiclesSortColumn::Year) => 2,
            Self::Vehicles(VehiclesSortColumn::Make | VehiclesSortColumn::Model) => 3,
            _ => 0,
        }
    }
}

fn close_filter_popup(window: &AppWindow, popup: &Rc<RefCell<Option<ActiveFilterPopup>>>) {
    *popup.borrow_mut() = None;
    window.set_filter_popup_visible(false);
    window.set_filter_popup_table(-1);
    window.set_filter_popup_column(-1);
    clear_tooltip(window);
}

fn sync_filter_popup_contents(window: &AppWindow, tables: &TableStates, target: ActiveFilterPopup) {
    window.set_filter_popup_table(target.table_index());
    window.set_filter_popup_column(target.column_index());
    window.set_filter_popup_title(format!("Filter {}", target.title()).into());
    window.set_filter_popup_mode(target.mode());

    match target {
        ActiveFilterPopup::Owners(OwnersSortColumn::Member) => {
            window.set_filter_yes_no_value(tables.owners.filter().member.index());
        }
        ActiveFilterPopup::Owners(OwnersSortColumn::Phone) => {
            window.set_filter_yes_no_value(tables.owners.filter().phone.index());
        }
        ActiveFilterPopup::Owners(OwnersSortColumn::Email) => {
            window.set_filter_yes_no_value(tables.owners.filter().email.index());
        }
        ActiveFilterPopup::Vehicles(VehiclesSortColumn::Featured) => {
            window.set_filter_yes_no_value(tables.vehicles.filter().featured.index());
        }
        ActiveFilterPopup::Vehicles(VehiclesSortColumn::Member) => {
            window.set_filter_yes_no_value(tables.vehicles.filter().member.index());
        }
        ActiveFilterPopup::Vehicles(VehiclesSortColumn::Phone) => {
            window.set_filter_yes_no_value(tables.vehicles.filter().phone.index());
        }
        ActiveFilterPopup::Vendors(VendorsSortColumn::Phone) => {
            window.set_filter_yes_no_value(tables.vendors.filter().phone.index());
        }
        ActiveFilterPopup::Shirts(TShirtsSortColumn::Phone) => {
            window.set_filter_yes_no_value(tables.tshirts.filter().phone.index());
        }
        ActiveFilterPopup::Owners(OwnersSortColumn::AmtDue) => {
            window.set_filter_amt_due_value(tables.owners.filter().amt_due.index());
        }
        ActiveFilterPopup::Vendors(VendorsSortColumn::AmtDue) => {
            window.set_filter_amt_due_value(tables.vendors.filter().amt_due.index());
        }
        ActiveFilterPopup::Shirts(TShirtsSortColumn::AmtDue) => {
            window.set_filter_amt_due_value(tables.tshirts.filter().amt_due.index());
        }
        ActiveFilterPopup::Vehicles(VehiclesSortColumn::Year) => {
            let min_text = tables
                .vehicles
                .filter()
                .year
                .min
                .map(|y| y.to_string())
                .unwrap_or_default();
            let max_text = tables
                .vehicles
                .filter()
                .year
                .max
                .map(|y| y.to_string())
                .unwrap_or_default();
            window.set_filter_year_min_text(min_text.into());
            window.set_filter_year_max_text(max_text.into());
        }
        ActiveFilterPopup::Vehicles(VehiclesSortColumn::Make) => {
            let options: Vec<FilterOptionItem> = tables
                .vehicles
                .available_makes()
                .into_iter()
                .map(|label| FilterOptionItem {
                    selected: tables.vehicles.filter().make.is_selected(&label),
                    label: label.into(),
                })
                .collect();
            window.set_filter_multi_options(ModelRc::new(VecModel::from(options)));
        }
        ActiveFilterPopup::Vehicles(VehiclesSortColumn::Model) => {
            let options: Vec<FilterOptionItem> = tables
                .vehicles
                .available_models()
                .into_iter()
                .map(|label| FilterOptionItem {
                    selected: tables.vehicles.filter().model.is_selected(&label),
                    label: label.into(),
                })
                .collect();
            window.set_filter_multi_options(ModelRc::new(VecModel::from(options)));
        }
        _ => {}
    }
}

fn clear_tooltip(window: &AppWindow) {
    window.set_tooltip_visible(false);
    window.set_active_tooltip("".into());
}

fn show_error_modal_titled(window: &AppWindow, title: &str, message: String) {
    clear_tooltip(window);
    window.set_error_modal_title(title.into());
    window.set_error_modal_message(message.into());
    window.set_error_modal_visible(true);
}

fn show_error_modal(window: &AppWindow, message: String) {
    show_error_modal_titled(window, "Configuration Error", message);
}

fn vehicle_row_from_form(v: &crate::person_form::VehicleFormRow) -> PersonVehicleRow {
    PersonVehicleRow {
        car_number_label: v.car_number_label().into(),
        year: v.year.clone().into(),
        year_invalid: v.year_invalid,
        make: v.make.clone().into(),
        make_invalid: v.make_invalid,
        model: v.model.clone().into(),
        model_invalid: v.model_invalid,
        is_featured: v.is_featured,
    }
}

fn booth_row_from_form(b: &crate::person_form::BoothFormRow) -> PersonBoothRow {
    PersonBoothRow {
        quantity: b.quantity.clone().into(),
        quantity_invalid: b.quantity_invalid,
        company_name: b.company_name.clone().into(),
        description: b.description.clone().into(),
        description_invalid: b.description_invalid,
    }
}

fn sync_person_vehicles(
    window: &AppWindow,
    model: &Rc<VecModel<PersonVehicleRow>>,
    form: &PersonFormState,
) {
    let rows: Vec<PersonVehicleRow> = form.vehicles.iter().map(vehicle_row_from_form).collect();
    model.set_vec(rows);
    window.set_person_vehicles(ModelRc::from(model.clone()));
}

fn sync_person_booths(
    window: &AppWindow,
    model: &Rc<VecModel<PersonBoothRow>>,
    form: &PersonFormState,
) {
    let rows: Vec<PersonBoothRow> = form.booths.iter().map(booth_row_from_form).collect();
    model.set_vec(rows);
    window.set_person_booths(ModelRc::from(model.clone()));
}

fn sync_person_fees_and_dirty(window: &AppWindow, form: &PersonFormState) {
    window.set_person_owed_text(form.owed_text.clone().into());
    window.set_person_due_text(form.due_text.clone().into());
    window.set_person_due_overpaid(form.is_overpaid);
    window.set_person_dialog_dirty(form.is_dirty());
}

fn sync_person_invalid_flags(window: &AppWindow, form: &PersonFormState) {
    window.set_person_first_name_invalid(form.first_name_invalid);
    window.set_person_last_name_invalid(form.last_name_invalid);
    window.set_person_street_address_invalid(form.street_address_invalid);
    window.set_person_city_invalid(form.city_invalid);
    window.set_person_zip_invalid(form.zip_invalid);
    window.set_person_phone_invalid(form.phone_invalid);
    window.set_person_email_invalid(form.email_invalid);
    window.set_person_paid_invalid(form.fees_paid_invalid);
    window.set_person_tshirt_s_invalid(form.tshirt_invalid[0]);
    window.set_person_tshirt_m_invalid(form.tshirt_invalid[1]);
    window.set_person_tshirt_l_invalid(form.tshirt_invalid[2]);
    window.set_person_tshirt_xl_invalid(form.tshirt_invalid[3]);
    window.set_person_tshirt_xxl_invalid(form.tshirt_invalid[4]);
    window.set_person_tshirt_xxxl_invalid(form.tshirt_invalid[5]);
}

fn sync_person_form_to_window(
    window: &AppWindow,
    vehicles_model: &Rc<VecModel<PersonVehicleRow>>,
    booths_model: &Rc<VecModel<PersonBoothRow>>,
    form: &PersonFormState,
) {
    window.set_person_dialog_title(form.title().into());
    window.set_person_state_index(form.state_index as i32);
    window.set_person_first_name(form.first_name.clone().into());
    window.set_person_last_name(form.last_name.clone().into());
    window.set_person_street_address(form.street_address.clone().into());
    window.set_person_city(form.city.clone().into());
    window.set_person_zip(form.zip.clone().into());
    window.set_person_phone(form.phone.clone().into());
    window.set_person_email(form.email.clone().into());
    window.set_person_is_club_member(form.is_club_member);
    window.set_person_paid(form.fees_paid.clone().into());
    window.set_person_tshirt_s(form.tshirt_qtys[0].clone().into());
    window.set_person_tshirt_m(form.tshirt_qtys[1].clone().into());
    window.set_person_tshirt_l(form.tshirt_qtys[2].clone().into());
    window.set_person_tshirt_xl(form.tshirt_qtys[3].clone().into());
    window.set_person_tshirt_xxl(form.tshirt_qtys[4].clone().into());
    window.set_person_tshirt_xxxl(form.tshirt_qtys[5].clone().into());
    sync_person_invalid_flags(window, form);
    sync_person_vehicles(window, vehicles_model, form);
    sync_person_booths(window, booths_model, form);
    sync_person_fees_and_dirty(window, form);
}

fn refresh_next_car_number(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    form_state: &Rc<RefCell<ConfigFormState>>,
) {
    let next_result = {
        let borrow = active_db.borrow();
        let Some(db) = borrow.as_ref() else {
            return;
        };
        get_next_car_number(db)
    };
    if let Ok(next) = next_result {
        form_state.borrow_mut().set_next_car_number(next);
        window.set_config_next_car_number(next.to_string().into());
    }
}

fn close_person_dialog(
    window: &AppWindow,
    person_form: &Rc<RefCell<Option<PersonFormState>>>,
    pending_delete: &Rc<RefCell<Option<i64>>>,
) {
    *person_form.borrow_mut() = None;
    *pending_delete.borrow_mut() = None;
    window.set_pending_focus_vehicle_index(-1);
    window.set_pending_focus_booth_index(-1);
    window.set_person_delete_confirm_visible(false);
    window.set_person_dialog_visible(false);
    clear_tooltip(window);
}

fn tab_label(index: i32) -> Option<&'static str> {
    match index {
        0 => Some("Configuration"),
        1 => Some("People"),
        2 => Some("Owners"),
        3 => Some("Vehicles"),
        4 => Some("Vendors"),
        5 => Some("Shirts"),
        6 => Some("Cards"),
        7 => Some("Import/Export"),
        8 => Some("About"),
        _ => None,
    }
}

fn sync_owners_to_window(window: &AppWindow, state: &OwnersTableState) {
    let rows: Vec<OwnersTableRow> = state
        .rows()
        .iter()
        .map(|row| OwnersTableRow {
            id: row.person_id.to_string().into(),
            person_id: row.person_id.to_string().into(),
            name: row.display_name.clone().into(),
            is_club_member: row.is_club_member,
            phone: row.phone_text.clone().into(),
            email: row.email_text.clone().into(),
            vehicle_numbers: row.vehicle_numbers_text.clone().into(),
            amt_due: row.due_text.clone().into(),
            due_overpaid: row.is_overpaid,
        })
        .collect();
    window.set_owners_rows(ModelRc::new(VecModel::from(rows)));
    window.set_owners_totals(match state.totals() {
        Some(t) => OwnersTableTotalsRow {
            name: t.name_text.into(),
            member: t.member_text.into(),
            vehicles: t.vehicles_text.into(),
            amt_due: t.amt_due_text.into(),
            due_overpaid: t.is_overpaid,
        },
        None => OwnersTableTotalsRow::default(),
    });
    window.set_owners_sort_column(state.sort_column().index());
    window.set_owners_sort_ascending(state.sort_direction().is_ascending());
    window.set_owners_empty_message(state.empty_message().into());
    let f = state.filter();
    window.set_owners_filter_member_active(f.column_is_active(OwnersSortColumn::Member));
    window.set_owners_filter_member_tooltip(f.column_tooltip(OwnersSortColumn::Member).into());
    window.set_owners_filter_phone_active(f.column_is_active(OwnersSortColumn::Phone));
    window.set_owners_filter_phone_tooltip(f.column_tooltip(OwnersSortColumn::Phone).into());
    window.set_owners_filter_email_active(f.column_is_active(OwnersSortColumn::Email));
    window.set_owners_filter_email_tooltip(f.column_tooltip(OwnersSortColumn::Email).into());
    window.set_owners_filter_amt_due_active(f.column_is_active(OwnersSortColumn::AmtDue));
    window.set_owners_filter_amt_due_tooltip(f.column_tooltip(OwnersSortColumn::AmtDue).into());
}

fn sync_vehicles_to_window(window: &AppWindow, state: &VehiclesTableState) {
    let rows: Vec<VehiclesTableRow> = state
        .rows()
        .iter()
        .map(|row| VehiclesTableRow {
            id: row.car_number.to_string().into(),
            person_id: row.person_id.to_string().into(),
            car_number: row.car_number.to_string().into(),
            is_featured: row.is_featured,
            year: row.year.to_string().into(),
            make: row.make.clone().into(),
            model: row.model.clone().into(),
            name: row.display_name.clone().into(),
            is_club_member: row.is_club_member,
            phone: row.phone_text.clone().into(),
        })
        .collect();
    window.set_vehicles_rows(ModelRc::new(VecModel::from(rows)));
    window.set_vehicles_totals(match state.totals() {
        Some(t) => VehiclesTableTotalsRow {
            car_number: t.car_number_text.into(),
            vehicles: t.vehicles_text.into(),
            featured: t.featured_text.into(),
            member: t.member_text.into(),
        },
        None => VehiclesTableTotalsRow::default(),
    });
    window.set_vehicles_sort_column(state.sort_column().index());
    window.set_vehicles_sort_ascending(state.sort_direction().is_ascending());
    window.set_vehicles_empty_message(state.empty_message().into());
    let f = state.filter();
    window.set_vehicles_filter_year_active(f.column_is_active(VehiclesSortColumn::Year));
    window.set_vehicles_filter_year_tooltip(f.column_tooltip(VehiclesSortColumn::Year).into());
    window.set_vehicles_filter_make_active(f.column_is_active(VehiclesSortColumn::Make));
    window.set_vehicles_filter_make_tooltip(f.column_tooltip(VehiclesSortColumn::Make).into());
    window.set_vehicles_filter_model_active(f.column_is_active(VehiclesSortColumn::Model));
    window.set_vehicles_filter_model_tooltip(f.column_tooltip(VehiclesSortColumn::Model).into());
    window.set_vehicles_filter_featured_active(f.column_is_active(VehiclesSortColumn::Featured));
    window.set_vehicles_filter_featured_tooltip(
        f.column_tooltip(VehiclesSortColumn::Featured).into(),
    );
    window.set_vehicles_filter_member_active(f.column_is_active(VehiclesSortColumn::Member));
    window.set_vehicles_filter_member_tooltip(f.column_tooltip(VehiclesSortColumn::Member).into());
    window.set_vehicles_filter_phone_active(f.column_is_active(VehiclesSortColumn::Phone));
    window.set_vehicles_filter_phone_tooltip(f.column_tooltip(VehiclesSortColumn::Phone).into());
}

fn sync_vendors_to_window(window: &AppWindow, state: &VendorsTableState) {
    let rows: Vec<VendorsTableRow> = state
        .rows()
        .iter()
        .map(|row| VendorsTableRow {
            id: row.booth_id.to_string().into(),
            person_id: row.person_id.to_string().into(),
            name: row.display_name.clone().into(),
            company: row.company_text.clone().into(),
            phone: row.phone_text.clone().into(),
            spaces: row.quantity.to_string().into(),
            description: row.description.clone().into(),
            amt_due: row.due_text.clone().into(),
            due_overpaid: row.is_overpaid,
        })
        .collect();
    window.set_vendors_rows(ModelRc::new(VecModel::from(rows)));
    window.set_vendors_totals(match state.totals() {
        Some(t) => VendorsTableTotalsRow {
            name: t.name_text.into(),
            spaces: t.spaces_text.into(),
            amt_due: t.amt_due_text.into(),
            due_overpaid: t.is_overpaid,
        },
        None => VendorsTableTotalsRow::default(),
    });
    window.set_vendors_sort_column(state.sort_column().index());
    window.set_vendors_sort_ascending(state.sort_direction().is_ascending());
    window.set_vendors_empty_message(state.empty_message().into());
    let f = state.filter();
    window.set_vendors_filter_phone_active(f.column_is_active(VendorsSortColumn::Phone));
    window.set_vendors_filter_phone_tooltip(f.column_tooltip(VendorsSortColumn::Phone).into());
    window.set_vendors_filter_amt_due_active(f.column_is_active(VendorsSortColumn::AmtDue));
    window.set_vendors_filter_amt_due_tooltip(f.column_tooltip(VendorsSortColumn::AmtDue).into());
}

fn sync_tshirts_to_window(window: &AppWindow, state: &TShirtsTableState) {
    let rows: Vec<TShirtsTableRow> = state
        .rows()
        .iter()
        .map(|row| TShirtsTableRow {
            id: row.person_id.to_string().into(),
            person_id: row.person_id.to_string().into(),
            name: row.display_name.clone().into(),
            phone: row.phone_text.clone().into(),
            s: row.quantity_texts[0].clone().into(),
            m: row.quantity_texts[1].clone().into(),
            l: row.quantity_texts[2].clone().into(),
            xl: row.quantity_texts[3].clone().into(),
            xxl: row.quantity_texts[4].clone().into(),
            xxxl: row.quantity_texts[5].clone().into(),
            amt_due: row.due_text.clone().into(),
            due_overpaid: row.is_overpaid,
        })
        .collect();
    window.set_tshirts_rows(ModelRc::new(VecModel::from(rows)));
    window.set_tshirts_totals(match state.totals() {
        Some(t) => TShirtsTableTotalsRow {
            name: t.name_text.into(),
            s: t.size_texts[0].clone().into(),
            m: t.size_texts[1].clone().into(),
            l: t.size_texts[2].clone().into(),
            xl: t.size_texts[3].clone().into(),
            xxl: t.size_texts[4].clone().into(),
            xxxl: t.size_texts[5].clone().into(),
            amt_due: t.amt_due_text.into(),
            due_overpaid: t.is_overpaid,
        },
        None => TShirtsTableTotalsRow::default(),
    });
    window.set_tshirts_sort_column(state.sort_column().index());
    window.set_tshirts_sort_ascending(state.sort_direction().is_ascending());
    window.set_tshirts_empty_message(state.empty_message().into());
    let f = state.filter();
    window.set_tshirts_filter_phone_active(f.column_is_active(TShirtsSortColumn::Phone));
    window.set_tshirts_filter_phone_tooltip(f.column_tooltip(TShirtsSortColumn::Phone).into());
    window.set_tshirts_filter_amt_due_active(f.column_is_active(TShirtsSortColumn::AmtDue));
    window.set_tshirts_filter_amt_due_tooltip(f.column_tooltip(TShirtsSortColumn::AmtDue).into());
}

fn sync_all_tables_to_window(window: &AppWindow, tables: &TableStates) {
    sync_people_to_window(window, &tables.people);
    sync_owners_to_window(window, &tables.owners);
    sync_vehicles_to_window(window, &tables.vehicles);
    sync_vendors_to_window(window, &tables.vendors);
    sync_tshirts_to_window(window, &tables.tshirts);
}

fn sync_people_to_window(window: &AppWindow, state: &PeopleTableState) {
    let rows: Vec<PeopleTableRow> = state
        .rows()
        .iter()
        .map(|row| PeopleTableRow {
            id: row.id.to_string().into(),
            name: row.display_name.clone().into(),
            is_club_member: row.is_club_member,
            cars: row.car_count.to_string().into(),
            booths: row.booth_count.to_string().into(),
            tshirts: row.tshirt_count.to_string().into(),
            owed: row.owed_text.clone().into(),
            paid: row.paid_text.clone().into(),
            due: row.due_text.clone().into(),
            due_overpaid: row.is_overpaid,
        })
        .collect();
    window.set_people_rows(ModelRc::new(VecModel::from(rows)));
    window.set_people_totals(match state.totals() {
        Some(t) => PeopleTableTotalsRow {
            name: t.name_text.into(),
            member: t.member_text.into(),
            cars: t.cars_text.into(),
            booths: t.booths_text.into(),
            shirts: t.shirts_text.into(),
            due: t.due_text.into(),
            due_overpaid: t.is_overpaid,
        },
        None => PeopleTableTotalsRow::default(),
    });
    window.set_people_sort_column(state.sort_column().index());
    window.set_people_sort_ascending(state.sort_direction().is_ascending());
}

fn reload_all_tables_from_db(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    tables: &Rc<RefCell<TableStates>>,
) {
    let regs_result = {
        let borrow = active_db.borrow();
        let Some(db) = borrow.as_ref() else {
            return;
        };
        list_people(db)
    };
    match regs_result {
        Ok(regs) => {
            let mut state = tables.borrow_mut();
            state.set_from_registrations(&regs);
            sync_all_tables_to_window(window, &state);
        }
        Err(err) => {
            show_error_modal(window, err.to_string());
        }
    }
}

fn apply_tab_switch(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    tables: &Rc<RefCell<TableStates>>,
    index: i32,
    reload_tables: bool,
) {
    if let Some(label) = tab_label(index) {
        if (1..=5).contains(&index) && reload_tables {
            reload_all_tables_from_db(window, active_db, tables);
        }
        window.set_filter_popup_visible(false);
        window.set_filter_popup_table(-1);
        window.set_filter_popup_column(-1);
        window.set_license_modal_visible(false);
        window.set_active_tab_index(index);
        window.set_active_tab_label(label.into());
        clear_tooltip(window);
    }
}

fn open_person_edit_dialog(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    person_form: &Rc<RefCell<Option<PersonFormState>>>,
    vehicles_model: &Rc<VecModel<PersonVehicleRow>>,
    booths_model: &Rc<VecModel<PersonBoothRow>>,
    pending_delete: &Rc<RefCell<Option<i64>>>,
    id_str: &str,
) {
    let Ok(person_id) = id_str.parse::<i64>() else {
        return;
    };
    let load_result = {
        let borrow = active_db.borrow();
        let Some(db) = borrow.as_ref() else {
            return;
        };
        get_show_prices(db).and_then(|prices| get_person(db, person_id).map(|r| (r, prices)))
    };
    match load_result {
        Ok((reg, prices)) => {
            let form = PersonFormState::from_registration(&reg, prices);
            window.set_pending_focus_vehicle_index(-1);
            window.set_pending_focus_booth_index(-1);
            sync_person_form_to_window(window, vehicles_model, booths_model, &form);
            *person_form.borrow_mut() = Some(form);
            *pending_delete.borrow_mut() = None;
            window.set_filter_popup_visible(false);
            window.set_filter_popup_table(-1);
            window.set_filter_popup_column(-1);
            window.set_person_delete_confirm_visible(false);
            window.set_person_dialog_visible(true);
            clear_tooltip(window);
        }
        Err(err) => {
            show_error_modal_titled(window, "Person Error", err.to_string());
        }
    }
}

fn get_field_text_from_window(window: &AppWindow, field: ConfigField) -> String {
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

fn sync_field_text(window: &AppWindow, field: ConfigField, value: &str) {
    match field {
        ConfigField::MemberVehicle => window.set_config_member_fee(value.into()),
        ConfigField::NonMemberVehicle => window.set_config_non_member_fee(value.into()),
        ConfigField::BoothSpace => window.set_config_booth_fee(value.into()),
        ConfigField::TShirtS => window.set_config_tshirt_s(value.into()),
        ConfigField::TShirtM => window.set_config_tshirt_m(value.into()),
        ConfigField::TShirtL => window.set_config_tshirt_l(value.into()),
        ConfigField::TShirtXl => window.set_config_tshirt_xl(value.into()),
        ConfigField::TShirtXxl => window.set_config_tshirt_xxl(value.into()),
        ConfigField::TShirtXxxl => window.set_config_tshirt_xxxl(value.into()),
    }
}

fn sync_field_invalid(window: &AppWindow, field: ConfigField, invalid: bool) {
    match field {
        ConfigField::MemberVehicle => window.set_config_member_fee_invalid(invalid),
        ConfigField::NonMemberVehicle => window.set_config_non_member_fee_invalid(invalid),
        ConfigField::BoothSpace => window.set_config_booth_fee_invalid(invalid),
        ConfigField::TShirtS => window.set_config_tshirt_s_invalid(invalid),
        ConfigField::TShirtM => window.set_config_tshirt_m_invalid(invalid),
        ConfigField::TShirtL => window.set_config_tshirt_l_invalid(invalid),
        ConfigField::TShirtXl => window.set_config_tshirt_xl_invalid(invalid),
        ConfigField::TShirtXxl => window.set_config_tshirt_xxl_invalid(invalid),
        ConfigField::TShirtXxxl => window.set_config_tshirt_xxxl_invalid(invalid),
    }
}

fn sync_date_picker_to_window(window: &AppWindow, picker: Option<&DatePickerState>) {
    match picker {
        Some(state) => {
            let days: Vec<CalendarDayCell> = state
                .cells()
                .into_iter()
                .map(|c| CalendarDayCell {
                    label: c.label.into(),
                    year: c.year,
                    month: i32::from(c.month),
                    day: i32::from(c.day),
                    in_month: c.in_month,
                    is_selected: c.is_selected,
                })
                .collect();
            window.set_date_picker_title(state.title().into());
            window.set_date_picker_month_label(state.month_year_label().into());
            window.set_date_picker_days(ModelRc::new(VecModel::from(days)));
            window.set_date_picker_visible(true);
            clear_tooltip(window);
        }
        None => {
            window.set_date_picker_visible(false);
            window
                .set_date_picker_days(ModelRc::new(VecModel::from(Vec::<CalendarDayCell>::new())));
        }
    }
}

fn sync_form_to_window(window: &AppWindow, form: &ConfigFormState) {
    window.set_config_show_name(form.show_name().into());
    window.set_config_start_date(form.start_date().into());
    window.set_config_start_date_invalid(form.is_start_date_invalid());
    window.set_config_end_date(form.end_date().into());
    window.set_config_end_date_invalid(form.is_end_date_invalid());
    for field in ConfigField::ALL {
        sync_field_text(window, field, form.text(field));
        sync_field_invalid(window, field, form.is_invalid(field));
    }
    window.set_config_next_car_number(form.next_car_number().to_string().into());
    window.set_has_unsaved_changes(form.is_dirty());
}

fn sync_status_to_window(window: &AppWindow, form: &ConfigFormState) {
    window.set_config_start_date_invalid(form.is_start_date_invalid());
    window.set_config_end_date_invalid(form.is_end_date_invalid());
    for field in ConfigField::ALL {
        sync_field_invalid(window, field, form.is_invalid(field));
    }
    window.set_has_unsaved_changes(form.is_dirty());
}

fn activate_database(
    window: &AppWindow,
    dialogs: &dyn SystemDialogs,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    form_state: &Rc<RefCell<ConfigFormState>>,
    tables: &Rc<RefCell<TableStates>>,
    pending_action: &Rc<RefCell<Option<PendingLeaveAction>>>,
    db: ShowDatabase,
) {
    let config = match get_show_config(&db) {
        Ok(config) => config,
        Err(err) => {
            let _ = db.close();
            dialogs.show_error(&err.to_string());
            return;
        }
    };
    let next_car_number = match get_next_car_number(&db) {
        Ok(next) => next,
        Err(err) => {
            let _ = db.close();
            dialogs.show_error(&err.to_string());
            return;
        }
    };
    let regs = match list_people(&db) {
        Ok(regs) => regs,
        Err(err) => {
            let _ = db.close();
            dialogs.show_error(&err.to_string());
            return;
        }
    };

    let display_path = db.path().display().to_string();
    *active_db.borrow_mut() = Some(db);
    *pending_action.borrow_mut() = None;

    let form = ConfigFormState::from_db(config, next_car_number);
    sync_form_to_window(window, &form);
    *form_state.borrow_mut() = form;

    {
        let mut state = tables.borrow_mut();
        state.reset();
        state.set_from_registrations(&regs);
        sync_all_tables_to_window(window, &state);
    }

    window.set_active_database_path(display_path.into());
    window.set_active_tab_index(0);
    window.set_active_tab_label("Configuration".into());
    window.set_cards_selection_index(0);
    window.set_filter_popup_visible(false);
    window.set_filter_popup_table(-1);
    window.set_filter_popup_column(-1);
    sync_date_picker_to_window(window, None);
    window.set_unsaved_modal_visible(false);
    window.set_license_modal_visible(false);
    window.set_error_modal_visible(false);
    window.set_error_modal_message("".into());
    window.set_active_view("main".into());
    clear_tooltip(window);
}

#[allow(clippy::too_many_arguments)]
fn reset_to_launch(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    form_state: &Rc<RefCell<ConfigFormState>>,
    tables: &Rc<RefCell<TableStates>>,
    person_form: &Rc<RefCell<Option<PersonFormState>>>,
    pending_delete: &Rc<RefCell<Option<i64>>>,
    date_picker: &Rc<RefCell<Option<DatePickerState>>>,
    pending_action: &Rc<RefCell<Option<PendingLeaveAction>>>,
) {
    if let Some(db) = active_db.borrow_mut().take() {
        let _ = db.close();
    }
    *pending_action.borrow_mut() = None;
    *date_picker.borrow_mut() = None;
    sync_date_picker_to_window(window, None);
    close_person_dialog(window, person_form, pending_delete);
    let form = ConfigFormState::default();
    sync_form_to_window(window, &form);
    *form_state.borrow_mut() = form;

    {
        let mut state = tables.borrow_mut();
        state.reset();
        sync_all_tables_to_window(window, &state);
    }

    window.set_active_database_path("".into());
    window.set_active_tab_index(0);
    window.set_active_tab_label("Configuration".into());
    window.set_cards_selection_index(0);
    window.set_filter_popup_visible(false);
    window.set_filter_popup_table(-1);
    window.set_filter_popup_column(-1);
    window.set_unsaved_modal_visible(false);
    window.set_license_modal_visible(false);
    window.set_error_modal_visible(false);
    window.set_error_modal_message("".into());
    window.set_active_view("launch".into());
    clear_tooltip(window);
}

fn try_save_config(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    form_state: &Rc<RefCell<ConfigFormState>>,
    tables: &Rc<RefCell<TableStates>>,
) -> bool {
    let config = {
        let mut form = form_state.borrow_mut();
        let res = form.validate_all();
        sync_form_to_window(window, &form);
        match res {
            Ok(config) => config,
            Err(errors) => {
                let msg = ConfigFormState::format_validation_error(&errors);
                show_error_modal(window, msg);
                return false;
            }
        }
    };

    let save_result = {
        let mut db_borrow = active_db.borrow_mut();
        match db_borrow.as_mut() {
            Some(db) => update_show_config(db, &config),
            None => Err(RegistrationError::Storage(StorageError::NoActiveDatabase)),
        }
    };

    match save_result {
        Ok(()) => {
            let mut form = form_state.borrow_mut();
            form.commit_saved(config);
            sync_form_to_window(window, &form);
            drop(form);
            reload_all_tables_from_db(window, active_db, tables);
            true
        }
        Err(err) => {
            show_error_modal(window, err.to_string());
            false
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn execute_leave_action(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    form_state: &Rc<RefCell<ConfigFormState>>,
    tables: &Rc<RefCell<TableStates>>,
    person_form: &Rc<RefCell<Option<PersonFormState>>>,
    pending_delete: &Rc<RefCell<Option<i64>>>,
    date_picker: &Rc<RefCell<Option<DatePickerState>>>,
    pending_action: &Rc<RefCell<Option<PendingLeaveAction>>>,
    on_exit: &Rc<dyn Fn()>,
    action: PendingLeaveAction,
) {
    match action {
        PendingLeaveAction::CloseDatabase => {
            reset_to_launch(
                window,
                active_db,
                form_state,
                tables,
                person_form,
                pending_delete,
                date_picker,
                pending_action,
            );
        }
        PendingLeaveAction::SwitchTab(index) => {
            *date_picker.borrow_mut() = None;
            sync_date_picker_to_window(window, None);
            apply_tab_switch(window, active_db, tables, index, true);
        }
        PendingLeaveAction::Exit => {
            on_exit();
            let _ = window.hide();
        }
    }
}

fn sync_import_conflict_to_window(window: &AppWindow, conflict: &ConflictPresentation) {
    clear_tooltip(window);
    window.set_import_conflict_pass_label(conflict.pass_label.clone().into());
    window.set_import_conflict_title(conflict.title.clone().into());
    window.set_import_conflict_subtitle(conflict.subtitle.clone().into());
    window.set_import_conflict_existing_label(conflict.existing_label.clone().into());
    window.set_import_conflict_imported_label(conflict.imported_label.clone().into());
    window.set_import_conflict_candidate_index(conflict.candidate_index as i32);
    window.set_import_conflict_candidate_count(conflict.candidate_count as i32);
    let rows: Vec<ConflictFieldRow> = conflict
        .fields
        .iter()
        .map(|f| ConflictFieldRow {
            label: f.label.clone().into(),
            existing_value: f.existing_value.clone().into(),
            imported_value: f.imported_value.clone().into(),
            differs: f.differs,
        })
        .collect();
    window.set_import_conflict_fields(ModelRc::from(Rc::new(VecModel::from(rows))));
    window.set_import_conflict_visible(true);
}

fn hide_import_conflict(window: &AppWindow) {
    window.set_import_conflict_visible(false);
    window.set_import_conflict_fields(ModelRc::from(Rc::new(
        VecModel::<ConflictFieldRow>::default(),
    )));
}

#[allow(clippy::too_many_arguments)]
fn advance_or_commit_csv_import(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    tables: &Rc<RefCell<TableStates>>,
    form_state: &Rc<RefCell<ConfigFormState>>,
    dialogs: &Rc<dyn SystemDialogs>,
    import_session: &Rc<RefCell<Option<CsvImportSession>>>,
) {
    let conflict = import_session
        .borrow()
        .as_ref()
        .and_then(CsvImportSession::current_conflict);
    if let Some(c) = conflict {
        sync_import_conflict_to_window(window, &c);
        return;
    }

    hide_import_conflict(window);
    let Some(session) = import_session.borrow_mut().take() else {
        return;
    };
    let plan = match session.into_plan() {
        Ok(p) => p,
        Err(err) => {
            dialogs.show_error(&err.to_string());
            return;
        }
    };

    let commit_result = {
        let mut borrow = active_db.borrow_mut();
        let Some(db) = borrow.as_mut() else {
            return;
        };
        commit_csv_import(db, &plan)
    };

    match commit_result {
        Ok(summary) => {
            reload_all_tables_from_db(window, active_db, tables);
            refresh_next_car_number(window, active_db, form_state);
            show_error_modal_titled(window, "Import Complete", summary.format_message());
        }
        Err(err) => {
            dialogs.show_error(&format!("Could not import CSV registrations: {err}"));
        }
    }
}

/// Wires `AppWindow` callbacks to `show-storage`, `registration-core`, `SystemDialogs`, and an exit handler.
pub fn wire_app(
    window: &AppWindow,
    dialogs: Rc<dyn SystemDialogs>,
    on_exit: Rc<dyn Fn()>,
) -> AppController {
    let active_db = Rc::new(RefCell::new(None));
    let form_state = Rc::new(RefCell::new(ConfigFormState::default()));
    let tables = Rc::new(RefCell::new(TableStates::default()));
    let person_form: Rc<RefCell<Option<PersonFormState>>> = Rc::new(RefCell::new(None));
    let person_vehicles_model: Rc<VecModel<PersonVehicleRow>> = Rc::new(VecModel::from(Vec::new()));
    let person_booths_model: Rc<VecModel<PersonBoothRow>> = Rc::new(VecModel::from(Vec::new()));
    window.set_person_vehicles(ModelRc::from(person_vehicles_model.clone()));
    window.set_person_booths(ModelRc::from(person_booths_model.clone()));
    let pending_delete: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(None));
    let date_picker: Rc<RefCell<Option<DatePickerState>>> = Rc::new(RefCell::new(None));
    let pending_action = Rc::new(RefCell::new(None));
    let active_filter_popup: Rc<RefCell<Option<ActiveFilterPopup>>> = Rc::new(RefCell::new(None));

    let state_options: Vec<slint::SharedString> =
        state_names().into_iter().map(Into::into).collect();
    window.set_person_state_options(ModelRc::new(VecModel::from(state_options)));

    window.set_about_app_version(format!("Version {}", env!("CARGO_PKG_VERSION")).into());
    window.set_license_modal_text(include_str!("../LICENSE").into());

    {
        let window_weak = window.as_weak();
        let dialogs = dialogs.clone();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let tables = tables.clone();
        let pending_action = pending_action.clone();
        window.on_open_clicked(move || {
            let filters = database_file_filters();
            let Some(path) = dialogs.open_sqlite_file(&filters) else {
                return;
            };
            match ShowDatabase::open_existing(&path) {
                Ok(db) => {
                    if let Some(window) = window_weak.upgrade() {
                        activate_database(
                            &window,
                            dialogs.as_ref(),
                            &active_db,
                            &form_state,
                            &tables,
                            &pending_action,
                            db,
                        );
                    }
                }
                Err(err) => {
                    dialogs.show_error(&err.to_string());
                }
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let dialogs = dialogs.clone();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let tables = tables.clone();
        let pending_action = pending_action.clone();
        window.on_new_clicked(move || {
            let filters = database_file_filters();
            let Some(path) = dialogs.save_sqlite_file(&filters) else {
                return;
            };
            match ShowDatabase::create_new(&path) {
                Ok(db) => {
                    if let Some(window) = window_weak.upgrade() {
                        activate_database(
                            &window,
                            dialogs.as_ref(),
                            &active_db,
                            &form_state,
                            &tables,
                            &pending_action,
                            db,
                        );
                    }
                }
                Err(err) => {
                    dialogs.show_error(&err.to_string());
                }
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        window.on_config_show_name_edited(move |value| {
            let mut form = form_state.borrow_mut();
            let text = value.to_string();
            form.set_show_name(text.clone());
            if let Some(window) = window_weak.upgrade() {
                if window.get_config_show_name().as_str() != text {
                    window.set_config_show_name(text.into());
                }
                sync_status_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        window.on_config_show_name_blur(move || {
            let mut form = form_state.borrow_mut();
            form.blur_show_name();
            if let Some(window) = window_weak.upgrade() {
                if window.get_config_show_name().as_str() != form.show_name() {
                    window.set_config_show_name(form.show_name().into());
                }
                sync_status_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        window.on_config_start_date_edited(move |value| {
            let mut form = form_state.borrow_mut();
            let text = value.to_string();
            form.set_start_date(text.clone());
            if let Some(window) = window_weak.upgrade() {
                if window.get_config_start_date().as_str() != text {
                    window.set_config_start_date(text.into());
                }
                sync_status_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        window.on_config_start_date_blur(move || {
            let mut form = form_state.borrow_mut();
            form.blur_start_date();
            if let Some(window) = window_weak.upgrade() {
                window.set_config_start_date(form.start_date().into());
                sync_status_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        window.on_config_end_date_edited(move |value| {
            let mut form = form_state.borrow_mut();
            let text = value.to_string();
            form.set_end_date(text.clone());
            if let Some(window) = window_weak.upgrade() {
                if window.get_config_end_date().as_str() != text {
                    window.set_config_end_date(text.into());
                }
                sync_status_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        window.on_config_end_date_blur(move || {
            let mut form = form_state.borrow_mut();
            form.blur_end_date();
            if let Some(window) = window_weak.upgrade() {
                window.set_config_end_date(form.end_date().into());
                sync_status_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        let date_picker = date_picker.clone();
        window.on_config_pick_start_date(move || {
            let form = form_state.borrow();
            let picker = DatePickerState::open(
                DatePickerTarget::StartDate,
                form.parsed_start_date(),
                form.parsed_end_date(),
            );
            drop(form);
            if let Some(window) = window_weak.upgrade() {
                sync_date_picker_to_window(&window, Some(&picker));
            }
            *date_picker.borrow_mut() = Some(picker);
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        let date_picker = date_picker.clone();
        window.on_config_pick_end_date(move || {
            let form = form_state.borrow();
            let picker = DatePickerState::open(
                DatePickerTarget::EndDate,
                form.parsed_end_date(),
                form.parsed_start_date(),
            );
            drop(form);
            if let Some(window) = window_weak.upgrade() {
                sync_date_picker_to_window(&window, Some(&picker));
            }
            *date_picker.borrow_mut() = Some(picker);
        });
    }

    {
        let window_weak = window.as_weak();
        let date_picker = date_picker.clone();
        window.on_date_picker_prev_month(move || {
            let mut dp = date_picker.borrow_mut();
            let Some(picker) = dp.as_mut() else {
                return;
            };
            picker.prev_month();
            if let Some(window) = window_weak.upgrade() {
                sync_date_picker_to_window(&window, Some(picker));
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let date_picker = date_picker.clone();
        window.on_date_picker_next_month(move || {
            let mut dp = date_picker.borrow_mut();
            let Some(picker) = dp.as_mut() else {
                return;
            };
            picker.next_month();
            if let Some(window) = window_weak.upgrade() {
                sync_date_picker_to_window(&window, Some(picker));
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        let date_picker = date_picker.clone();
        window.on_date_picker_day_clicked(move |year, month, day| {
            let Ok(month_u8) = u8::try_from(month) else {
                return;
            };
            let Ok(day_u8) = u8::try_from(day) else {
                return;
            };
            let Some(date) = CalendarDate::new(year, month_u8, day_u8) else {
                return;
            };
            let Some(picker) = date_picker.borrow_mut().take() else {
                return;
            };
            let mut form = form_state.borrow_mut();
            match picker.target {
                DatePickerTarget::StartDate => form.pick_start_date(date),
                DatePickerTarget::EndDate => form.pick_end_date(date),
            }
            if let Some(window) = window_weak.upgrade() {
                sync_date_picker_to_window(&window, None);
                window.set_config_start_date(form.start_date().into());
                window.set_config_end_date(form.end_date().into());
                sync_status_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        let date_picker = date_picker.clone();
        window.on_date_picker_today_clicked(move || {
            let Some(picker) = date_picker.borrow_mut().take() else {
                return;
            };
            let today = today_utc();
            let mut form = form_state.borrow_mut();
            match picker.target {
                DatePickerTarget::StartDate => form.pick_start_date(today),
                DatePickerTarget::EndDate => form.pick_end_date(today),
            }
            if let Some(window) = window_weak.upgrade() {
                sync_date_picker_to_window(&window, None);
                window.set_config_start_date(form.start_date().into());
                window.set_config_end_date(form.end_date().into());
                sync_status_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        let date_picker = date_picker.clone();
        window.on_date_picker_clear_clicked(move || {
            let Some(picker) = date_picker.borrow_mut().take() else {
                return;
            };
            let mut form = form_state.borrow_mut();
            match picker.target {
                DatePickerTarget::StartDate => form.clear_start_date(),
                DatePickerTarget::EndDate => form.clear_end_date(),
            }
            if let Some(window) = window_weak.upgrade() {
                sync_date_picker_to_window(&window, None);
                window.set_config_start_date(form.start_date().into());
                window.set_config_end_date(form.end_date().into());
                sync_status_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let date_picker = date_picker.clone();
        window.on_date_picker_cancel_clicked(move || {
            *date_picker.borrow_mut() = None;
            if let Some(window) = window_weak.upgrade() {
                sync_date_picker_to_window(&window, None);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        window.on_config_field_edited(move |index, value| {
            let Some(field) = ConfigField::from_index(index) else {
                return;
            };
            let mut form = form_state.borrow_mut();
            let text = value.to_string();
            form.set_field(field, text.clone());
            if let Some(window) = window_weak.upgrade() {
                if get_field_text_from_window(&window, field) != text {
                    sync_field_text(&window, field, &text);
                }
                sync_status_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        window.on_config_field_blur(move |index| {
            let Some(field) = ConfigField::from_index(index) else {
                return;
            };
            let mut form = form_state.borrow_mut();
            form.normalize_field_on_blur(field);
            if let Some(window) = window_weak.upgrade() {
                sync_field_text(&window, field, form.text(field));
                sync_status_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let tables = tables.clone();
        window.on_config_save_clicked(move || {
            if let Some(window) = window_weak.upgrade() {
                let _ = try_save_config(&window, &active_db, &form_state, &tables);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let tables = tables.clone();
        window.on_people_header_clicked(move |index| {
            let Some(column) = PeopleSortColumn::from_index(index) else {
                return;
            };
            let mut state = tables.borrow_mut();
            state.people.click_header(column);
            if let Some(window) = window_weak.upgrade() {
                sync_people_to_window(&window, &state.people);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let tables = tables.clone();
        window.on_owners_header_clicked(move |index| {
            let Some(column) = OwnersSortColumn::from_index(index) else {
                return;
            };
            let mut state = tables.borrow_mut();
            state.owners.click_header(column);
            if let Some(window) = window_weak.upgrade() {
                sync_owners_to_window(&window, &state.owners);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let tables = tables.clone();
        window.on_vehicles_header_clicked(move |index| {
            let Some(column) = VehiclesSortColumn::from_index(index) else {
                return;
            };
            let mut state = tables.borrow_mut();
            state.vehicles.click_header(column);
            if let Some(window) = window_weak.upgrade() {
                sync_vehicles_to_window(&window, &state.vehicles);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let tables = tables.clone();
        window.on_vendors_header_clicked(move |index| {
            let Some(column) = VendorsSortColumn::from_index(index) else {
                return;
            };
            let mut state = tables.borrow_mut();
            state.vendors.click_header(column);
            if let Some(window) = window_weak.upgrade() {
                sync_vendors_to_window(&window, &state.vendors);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let tables = tables.clone();
        window.on_tshirts_header_clicked(move |index| {
            let Some(column) = TShirtsSortColumn::from_index(index) else {
                return;
            };
            let mut state = tables.borrow_mut();
            state.tshirts.click_header(column);
            if let Some(window) = window_weak.upgrade() {
                sync_tshirts_to_window(&window, &state.tshirts);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let person_form = person_form.clone();
        let person_vehicles_model = person_vehicles_model.clone();
        let person_booths_model = person_booths_model.clone();
        let pending_delete = pending_delete.clone();
        window.on_add_person_clicked(move || {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            let prices_result = {
                let borrow = active_db.borrow();
                let Some(db) = borrow.as_ref() else {
                    return;
                };
                get_show_prices(db)
            };
            match prices_result {
                Ok(prices) => {
                    let form = PersonFormState::new_add(prices);
                    window.set_pending_focus_vehicle_index(-1);
                    window.set_pending_focus_booth_index(-1);
                    sync_person_form_to_window(
                        &window,
                        &person_vehicles_model,
                        &person_booths_model,
                        &form,
                    );
                    *person_form.borrow_mut() = Some(form);
                    *pending_delete.borrow_mut() = None;
                    window.set_person_delete_confirm_visible(false);
                    window.set_person_dialog_visible(true);
                    clear_tooltip(&window);
                }
                Err(err) => {
                    show_error_modal_titled(&window, "Person Error", err.to_string());
                }
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let person_form = person_form.clone();
        let person_vehicles_model = person_vehicles_model.clone();
        let person_booths_model = person_booths_model.clone();
        let pending_delete = pending_delete.clone();
        window.on_people_row_clicked(move |id_str| {
            if let Some(window) = window_weak.upgrade() {
                open_person_edit_dialog(
                    &window,
                    &active_db,
                    &person_form,
                    &person_vehicles_model,
                    &person_booths_model,
                    &pending_delete,
                    &id_str,
                );
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let person_form = person_form.clone();
        let person_vehicles_model = person_vehicles_model.clone();
        let person_booths_model = person_booths_model.clone();
        let pending_delete = pending_delete.clone();
        window.on_owners_row_clicked(move |id_str| {
            if let Some(window) = window_weak.upgrade() {
                open_person_edit_dialog(
                    &window,
                    &active_db,
                    &person_form,
                    &person_vehicles_model,
                    &person_booths_model,
                    &pending_delete,
                    &id_str,
                );
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let person_form = person_form.clone();
        let person_vehicles_model = person_vehicles_model.clone();
        let person_booths_model = person_booths_model.clone();
        let pending_delete = pending_delete.clone();
        window.on_vehicles_row_clicked(move |id_str| {
            if let Some(window) = window_weak.upgrade() {
                open_person_edit_dialog(
                    &window,
                    &active_db,
                    &person_form,
                    &person_vehicles_model,
                    &person_booths_model,
                    &pending_delete,
                    &id_str,
                );
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let person_form = person_form.clone();
        let person_vehicles_model = person_vehicles_model.clone();
        let person_booths_model = person_booths_model.clone();
        let pending_delete = pending_delete.clone();
        window.on_vendors_row_clicked(move |id_str| {
            if let Some(window) = window_weak.upgrade() {
                open_person_edit_dialog(
                    &window,
                    &active_db,
                    &person_form,
                    &person_vehicles_model,
                    &person_booths_model,
                    &pending_delete,
                    &id_str,
                );
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let person_form = person_form.clone();
        let person_vehicles_model = person_vehicles_model.clone();
        let person_booths_model = person_booths_model.clone();
        let pending_delete = pending_delete.clone();
        window.on_tshirts_row_clicked(move |id_str| {
            if let Some(window) = window_weak.upgrade() {
                open_person_edit_dialog(
                    &window,
                    &active_db,
                    &person_form,
                    &person_vehicles_model,
                    &person_booths_model,
                    &pending_delete,
                    &id_str,
                );
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        window.on_person_text_edited(move |field_idx, value| {
            let Some(field) = PersonTextField::from_index(field_idx) else {
                return;
            };
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            let text = value.to_string();
            form.set_text_field(field, text.clone());
            if let Some(window) = window_weak.upgrade() {
                match field {
                    PersonTextField::FirstName => {
                        if window.get_person_first_name().as_str() != text {
                            window.set_person_first_name(text.into());
                        }
                    }
                    PersonTextField::LastName => {
                        if window.get_person_last_name().as_str() != text {
                            window.set_person_last_name(text.into());
                        }
                    }
                    PersonTextField::StreetAddress => {
                        if window.get_person_street_address().as_str() != text {
                            window.set_person_street_address(text.into());
                        }
                    }
                    PersonTextField::City => {
                        if window.get_person_city().as_str() != text {
                            window.set_person_city(text.into());
                        }
                    }
                    PersonTextField::Zip => {
                        if window.get_person_zip().as_str() != text {
                            window.set_person_zip(text.into());
                        }
                    }
                    PersonTextField::Phone => {
                        if window.get_person_phone().as_str() != text {
                            window.set_person_phone(text.into());
                        }
                    }
                    PersonTextField::Email => {
                        if window.get_person_email().as_str() != text {
                            window.set_person_email(text.into());
                        }
                    }
                    PersonTextField::FeesPaid => {
                        if window.get_person_paid().as_str() != text {
                            window.set_person_paid(text.into());
                        }
                    }
                }
                sync_person_invalid_flags(&window, form);
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        window.on_person_text_blur(move |field_idx| {
            let Some(field) = PersonTextField::from_index(field_idx) else {
                return;
            };
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            form.blur_text_field(field);
            if let Some(window) = window_weak.upgrade() {
                match field {
                    PersonTextField::FirstName => {
                        if window.get_person_first_name().as_str() != form.first_name {
                            window.set_person_first_name(form.first_name.clone().into());
                        }
                    }
                    PersonTextField::LastName => {
                        if window.get_person_last_name().as_str() != form.last_name {
                            window.set_person_last_name(form.last_name.clone().into());
                        }
                    }
                    PersonTextField::StreetAddress => {
                        if window.get_person_street_address().as_str() != form.street_address {
                            window.set_person_street_address(form.street_address.clone().into());
                        }
                    }
                    PersonTextField::City => {
                        if window.get_person_city().as_str() != form.city {
                            window.set_person_city(form.city.clone().into());
                        }
                    }
                    PersonTextField::Phone => {
                        window.set_person_phone(form.phone.clone().into());
                    }
                    PersonTextField::FeesPaid => {
                        window.set_person_paid(form.fees_paid.clone().into());
                    }
                    PersonTextField::Zip | PersonTextField::Email => {}
                }
                sync_person_invalid_flags(&window, form);
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        window.on_person_phone_blur(move || {
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            form.blur_phone();
            if let Some(window) = window_weak.upgrade() {
                window.set_person_phone(form.phone.clone().into());
                window.set_person_phone_invalid(form.phone_invalid);
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        window.on_person_paid_blur(move || {
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            form.blur_fees_paid();
            if let Some(window) = window_weak.upgrade() {
                window.set_person_paid(form.fees_paid.clone().into());
                window.set_person_paid_invalid(form.fees_paid_invalid);
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        window.on_person_state_selected(move |index| {
            if index < 0 {
                return;
            }
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            form.set_state_index(index as usize);
            if let Some(window) = window_weak.upgrade() {
                window.set_person_state_index(form.state_index as i32);
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        window.on_person_state_jump_letter(move |key| {
            let mut chars = key.chars();
            let (Some(ch), None) = (chars.next(), chars.next()) else {
                return false;
            };
            let Some(target_idx) = state_index_for_first_letter(ch) else {
                return false;
            };
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return false;
            };
            form.set_state_index(target_idx);
            if let Some(window) = window_weak.upgrade() {
                window.set_person_state_index(form.state_index as i32);
                sync_person_fees_and_dirty(&window, form);
            }
            true
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        window.on_person_member_toggled(move |checked| {
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            form.set_club_member(checked);
            if let Some(window) = window_weak.upgrade() {
                window.set_person_is_club_member(form.is_club_member);
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        let person_vehicles_model = person_vehicles_model.clone();
        window.on_person_add_vehicle(move || {
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            form.add_vehicle();
            let new_idx = form.vehicles.len() - 1;
            if let Some(window) = window_weak.upgrade() {
                window.set_pending_focus_vehicle_index(new_idx as i32);
                person_vehicles_model.push(vehicle_row_from_form(&form.vehicles[new_idx]));
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        let person_vehicles_model = person_vehicles_model.clone();
        window.on_person_remove_vehicle(move |index| {
            if index < 0 {
                return;
            }
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            form.remove_vehicle(index as usize);
            if let Some(window) = window_weak.upgrade() {
                window.set_pending_focus_vehicle_index(-1);
                sync_person_vehicles(&window, &person_vehicles_model, form);
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        let person_vehicles_model = person_vehicles_model.clone();
        window.on_person_vehicle_edited(move |index, field_idx, value| {
            if index < 0 {
                return;
            }
            let Some(field) = VehicleField::from_index(field_idx) else {
                return;
            };
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            let idx = index as usize;
            form.set_vehicle_field(idx, field, value.to_string());
            if let Some(row) = form.vehicles.get(idx) {
                person_vehicles_model.set_row_data(idx, vehicle_row_from_form(row));
            }
            if let Some(window) = window_weak.upgrade() {
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        let person_vehicles_model = person_vehicles_model.clone();
        window.on_person_vehicle_blur(move |index, field_idx| {
            if index < 0 {
                return;
            }
            let Some(field) = VehicleField::from_index(field_idx) else {
                return;
            };
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            let idx = index as usize;
            let before = form.vehicles.get(idx).cloned();
            form.blur_vehicle_field(idx, field);
            if let (Some(prev), Some(curr)) = (before, form.vehicles.get(idx))
                && &prev != curr
            {
                person_vehicles_model.set_row_data(idx, vehicle_row_from_form(curr));
            }
            if let Some(window) = window_weak.upgrade() {
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        let person_vehicles_model = person_vehicles_model.clone();
        window.on_person_vehicle_featured_toggled(move |index, checked| {
            if index < 0 {
                return;
            }
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            let idx = index as usize;
            form.set_vehicle_featured(idx, checked);
            if let Some(row) = form.vehicles.get(idx) {
                person_vehicles_model.set_row_data(idx, vehicle_row_from_form(row));
            }
            if let Some(window) = window_weak.upgrade() {
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        let person_booths_model = person_booths_model.clone();
        window.on_person_add_booth(move || {
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            form.add_booth();
            let new_idx = form.booths.len() - 1;
            if let Some(window) = window_weak.upgrade() {
                window.set_pending_focus_booth_index(new_idx as i32);
                person_booths_model.push(booth_row_from_form(&form.booths[new_idx]));
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        let person_booths_model = person_booths_model.clone();
        window.on_person_remove_booth(move |index| {
            if index < 0 {
                return;
            }
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            form.remove_booth(index as usize);
            if let Some(window) = window_weak.upgrade() {
                window.set_pending_focus_booth_index(-1);
                sync_person_booths(&window, &person_booths_model, form);
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        let person_booths_model = person_booths_model.clone();
        window.on_person_booth_edited(move |index, field_idx, value| {
            if index < 0 {
                return;
            }
            let Some(field) = BoothField::from_index(field_idx) else {
                return;
            };
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            let idx = index as usize;
            form.set_booth_field(idx, field, value.to_string());
            if let Some(row) = form.booths.get(idx) {
                person_booths_model.set_row_data(idx, booth_row_from_form(row));
            }
            if let Some(window) = window_weak.upgrade() {
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        let person_booths_model = person_booths_model.clone();
        window.on_person_booth_blur(move |index, field_idx| {
            if index < 0 {
                return;
            }
            let Some(field) = BoothField::from_index(field_idx) else {
                return;
            };
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            let idx = index as usize;
            let before = form.booths.get(idx).cloned();
            form.blur_booth_field(idx, field);
            if let (Some(prev), Some(curr)) = (before, form.booths.get(idx))
                && &prev != curr
            {
                person_booths_model.set_row_data(idx, booth_row_from_form(curr));
            }
            if let Some(window) = window_weak.upgrade() {
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        window.on_person_tshirt_edited(move |size_index, value| {
            if !(0..6).contains(&size_index) {
                return;
            }
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            let text = value.to_string();
            form.set_tshirt_qty(size_index as usize, text.clone());
            if let Some(window) = window_weak.upgrade() {
                match size_index {
                    0 => {
                        if window.get_person_tshirt_s().as_str() != text {
                            window.set_person_tshirt_s(text.into());
                        }
                    }
                    1 => {
                        if window.get_person_tshirt_m().as_str() != text {
                            window.set_person_tshirt_m(text.into());
                        }
                    }
                    2 => {
                        if window.get_person_tshirt_l().as_str() != text {
                            window.set_person_tshirt_l(text.into());
                        }
                    }
                    3 => {
                        if window.get_person_tshirt_xl().as_str() != text {
                            window.set_person_tshirt_xl(text.into());
                        }
                    }
                    4 => {
                        if window.get_person_tshirt_xxl().as_str() != text {
                            window.set_person_tshirt_xxl(text.into());
                        }
                    }
                    5 if window.get_person_tshirt_xxxl().as_str() != text => {
                        window.set_person_tshirt_xxxl(text.into());
                    }
                    _ => {}
                }
                sync_person_invalid_flags(&window, form);
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        window.on_person_tshirt_blur(move |size_index| {
            if !(0..6).contains(&size_index) {
                return;
            }
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            let idx = size_index as usize;
            form.blur_tshirt_qty(idx);
            let text = &form.tshirt_qtys[idx];
            if let Some(window) = window_weak.upgrade() {
                match size_index {
                    0 => {
                        if window.get_person_tshirt_s().as_str() != text {
                            window.set_person_tshirt_s(text.into());
                        }
                    }
                    1 => {
                        if window.get_person_tshirt_m().as_str() != text {
                            window.set_person_tshirt_m(text.into());
                        }
                    }
                    2 => {
                        if window.get_person_tshirt_l().as_str() != text {
                            window.set_person_tshirt_l(text.into());
                        }
                    }
                    3 => {
                        if window.get_person_tshirt_xl().as_str() != text {
                            window.set_person_tshirt_xl(text.into());
                        }
                    }
                    4 => {
                        if window.get_person_tshirt_xxl().as_str() != text {
                            window.set_person_tshirt_xxl(text.into());
                        }
                    }
                    5 if window.get_person_tshirt_xxxl().as_str() != text => {
                        window.set_person_tshirt_xxxl(text.into());
                    }
                    _ => {}
                }
                sync_person_invalid_flags(&window, form);
                sync_person_fees_and_dirty(&window, form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let tables = tables.clone();
        let person_form = person_form.clone();
        let person_vehicles_model = person_vehicles_model.clone();
        let person_booths_model = person_booths_model.clone();
        let pending_delete = pending_delete.clone();
        window.on_person_save_clicked(move || {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            let validated = {
                let mut pf = person_form.borrow_mut();
                let Some(form) = pf.as_mut() else {
                    return;
                };
                let res = form.validate_all();
                sync_person_form_to_window(
                    &window,
                    &person_vehicles_model,
                    &person_booths_model,
                    form,
                );
                res
            };
            let payload = match validated {
                Ok(payload) => payload,
                Err(errors) => {
                    let msg = PersonFormState::format_validation_error(&errors);
                    show_error_modal_titled(&window, "Person Validation Error", msg);
                    return;
                }
            };
            match payload {
                ValidatedPersonSave::DeletePerson(person_id) => {
                    *pending_delete.borrow_mut() = Some(person_id);
                    clear_tooltip(&window);
                    window.set_person_delete_confirm_visible(true);
                }
                ValidatedPersonSave::Create {
                    person,
                    items,
                    fees_paid_cents,
                } => {
                    let save_res = {
                        let mut db_borrow = active_db.borrow_mut();
                        match db_borrow.as_mut() {
                            Some(db) => {
                                create_person_with_paid(db, &person, &items, fees_paid_cents)
                            }
                            None => Err(RegistrationError::Storage(StorageError::NoActiveDatabase)),
                        }
                    };
                    match save_res {
                        Ok(_) => {
                            close_person_dialog(&window, &person_form, &pending_delete);
                            reload_all_tables_from_db(&window, &active_db, &tables);
                            refresh_next_car_number(&window, &active_db, &form_state);
                        }
                        Err(err) => {
                            show_error_modal_titled(&window, "Person Save Error", err.to_string());
                        }
                    }
                }
                ValidatedPersonSave::Update {
                    person_id,
                    person,
                    fees_paid_cents,
                    vehicles,
                    booths,
                    tshirts,
                } => {
                    let save_res = {
                        let mut db_borrow = active_db.borrow_mut();
                        match db_borrow.as_mut() {
                            Some(db) => save_person_registration(
                                db,
                                person_id,
                                &person,
                                fees_paid_cents,
                                &vehicles,
                                &booths,
                                &tshirts,
                            ),
                            None => Err(RegistrationError::Storage(StorageError::NoActiveDatabase)),
                        }
                    };
                    match save_res {
                        Ok(_) => {
                            close_person_dialog(&window, &person_form, &pending_delete);
                            reload_all_tables_from_db(&window, &active_db, &tables);
                            refresh_next_car_number(&window, &active_db, &form_state);
                        }
                        Err(err) => {
                            show_error_modal_titled(&window, "Person Save Error", err.to_string());
                        }
                    }
                }
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        let person_vehicles_model = person_vehicles_model.clone();
        let person_booths_model = person_booths_model.clone();
        window.on_person_reset_clicked(move || {
            let mut pf = person_form.borrow_mut();
            let Some(form) = pf.as_mut() else {
                return;
            };
            form.reset();
            if let Some(window) = window_weak.upgrade() {
                window.set_pending_focus_vehicle_index(-1);
                window.set_pending_focus_booth_index(-1);
                sync_person_form_to_window(
                    &window,
                    &person_vehicles_model,
                    &person_booths_model,
                    form,
                );
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let person_form = person_form.clone();
        let pending_delete = pending_delete.clone();
        window.on_person_cancel_clicked(move || {
            if let Some(window) = window_weak.upgrade() {
                close_person_dialog(&window, &person_form, &pending_delete);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let pending_delete = pending_delete.clone();
        window.on_person_delete_confirm_cancel(move || {
            *pending_delete.borrow_mut() = None;
            if let Some(window) = window_weak.upgrade() {
                window.set_person_delete_confirm_visible(false);
                clear_tooltip(&window);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let tables = tables.clone();
        let person_form = person_form.clone();
        let pending_delete = pending_delete.clone();
        window.on_person_delete_confirm_delete(move || {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            let Some(person_id) = pending_delete.borrow_mut().take() else {
                window.set_person_delete_confirm_visible(false);
                return;
            };
            let del_res = {
                let mut db_borrow = active_db.borrow_mut();
                match db_borrow.as_mut() {
                    Some(db) => delete_person(db, person_id),
                    None => Err(RegistrationError::Storage(StorageError::NoActiveDatabase)),
                }
            };
            match del_res {
                Ok(()) => {
                    close_person_dialog(&window, &person_form, &pending_delete);
                    reload_all_tables_from_db(&window, &active_db, &tables);
                }
                Err(err) => {
                    window.set_person_delete_confirm_visible(false);
                    show_error_modal_titled(&window, "Delete Error", err.to_string());
                }
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        window.on_config_reset_clicked(move || {
            let mut form = form_state.borrow_mut();
            form.reset();
            if let Some(window) = window_weak.upgrade() {
                sync_form_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let tables = tables.clone();
        let person_form = person_form.clone();
        let pending_delete = pending_delete.clone();
        let date_picker = date_picker.clone();
        let pending_action = pending_action.clone();
        window.on_close_database_clicked(move || {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            if form_state.borrow().is_dirty() {
                *pending_action.borrow_mut() = Some(PendingLeaveAction::CloseDatabase);
                clear_tooltip(&window);
                window.set_unsaved_modal_visible(true);
            } else {
                reset_to_launch(
                    &window,
                    &active_db,
                    &form_state,
                    &tables,
                    &person_form,
                    &pending_delete,
                    &date_picker,
                    &pending_action,
                );
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let tables = tables.clone();
        let date_picker = date_picker.clone();
        let pending_action = pending_action.clone();
        window.on_request_tab_switch(move |index| {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            if index == window.get_active_tab_index() {
                return;
            }
            if form_state.borrow().is_dirty() {
                *pending_action.borrow_mut() = Some(PendingLeaveAction::SwitchTab(index));
                clear_tooltip(&window);
                window.set_unsaved_modal_visible(true);
            } else {
                *date_picker.borrow_mut() = None;
                sync_date_picker_to_window(&window, None);
                apply_tab_switch(&window, &active_db, &tables, index, true);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let pending_action = pending_action.clone();
        window.on_unsaved_cancel_clicked(move || {
            *pending_action.borrow_mut() = None;
            if let Some(window) = window_weak.upgrade() {
                window.set_unsaved_modal_visible(false);
                clear_tooltip(&window);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let tables = tables.clone();
        let person_form = person_form.clone();
        let pending_delete = pending_delete.clone();
        let date_picker = date_picker.clone();
        let pending_action = pending_action.clone();
        let on_exit = on_exit.clone();
        window.on_unsaved_discard_clicked(move || {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            window.set_unsaved_modal_visible(false);
            clear_tooltip(&window);
            let action = pending_action.borrow_mut().take();
            {
                let mut form = form_state.borrow_mut();
                form.reset();
                sync_form_to_window(&window, &form);
            }
            if let Some(action) = action {
                execute_leave_action(
                    &window,
                    &active_db,
                    &form_state,
                    &tables,
                    &person_form,
                    &pending_delete,
                    &date_picker,
                    &pending_action,
                    &on_exit,
                    action,
                );
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let tables = tables.clone();
        let person_form = person_form.clone();
        let pending_delete = pending_delete.clone();
        let date_picker = date_picker.clone();
        let pending_action = pending_action.clone();
        let on_exit = on_exit.clone();
        window.on_unsaved_save_clicked(move || {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            window.set_unsaved_modal_visible(false);
            clear_tooltip(&window);
            let action = pending_action.borrow_mut().take();
            if try_save_config(&window, &active_db, &form_state, &tables)
                && let Some(action) = action
            {
                if let PendingLeaveAction::SwitchTab(index) = action {
                    // `try_save_config` already refreshed all tables.
                    *date_picker.borrow_mut() = None;
                    sync_date_picker_to_window(&window, None);
                    apply_tab_switch(&window, &active_db, &tables, index, false);
                } else {
                    execute_leave_action(
                        &window,
                        &active_db,
                        &form_state,
                        &tables,
                        &person_form,
                        &pending_delete,
                        &date_picker,
                        &pending_action,
                        &on_exit,
                        action,
                    );
                }
            }
        });
    }

    {
        let window_weak = window.as_weak();
        window.on_error_modal_dismissed(move || {
            if let Some(window) = window_weak.upgrade() {
                window.set_error_modal_visible(false);
                window.set_error_modal_message("".into());
                clear_tooltip(&window);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let tables = tables.clone();
        let active_filter_popup = active_filter_popup.clone();
        window.on_filter_icon_clicked(move |table_idx, col_idx, ax, ay, aw, ah| {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            let Some(target) = ActiveFilterPopup::from_indices(table_idx, col_idx) else {
                return;
            };
            if window.get_filter_popup_visible() && *active_filter_popup.borrow() == Some(target) {
                close_filter_popup(&window, &active_filter_popup);
                return;
            }
            *active_filter_popup.borrow_mut() = Some(target);
            window.set_filter_popup_anchor_x(ax);
            window.set_filter_popup_anchor_y(ay);
            window.set_filter_popup_anchor_width(aw);
            window.set_filter_popup_anchor_height(ah);
            {
                let state = tables.borrow();
                sync_filter_popup_contents(&window, &state, target);
            }
            clear_tooltip(&window);
            window.set_filter_popup_visible(true);
        });
    }

    {
        let window_weak = window.as_weak();
        let active_filter_popup = active_filter_popup.clone();
        window.on_filter_popup_closed(move || {
            if let Some(window) = window_weak.upgrade() {
                close_filter_popup(&window, &active_filter_popup);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let tables = tables.clone();
        let active_filter_popup = active_filter_popup.clone();
        window.on_filter_yes_no_selected(move |value_idx| {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            if !window.get_filter_popup_visible() {
                return;
            }
            let Some(target) = *active_filter_popup.borrow() else {
                return;
            };
            let val = YesNoFilter::from_index(value_idx);
            let mut state = tables.borrow_mut();
            match target {
                ActiveFilterPopup::Owners(OwnersSortColumn::Member) => {
                    state.owners.filter_mut().member = val;
                    state.owners.refresh();
                    sync_owners_to_window(&window, &state.owners);
                }
                ActiveFilterPopup::Owners(OwnersSortColumn::Phone) => {
                    state.owners.filter_mut().phone = val;
                    state.owners.refresh();
                    sync_owners_to_window(&window, &state.owners);
                }
                ActiveFilterPopup::Owners(OwnersSortColumn::Email) => {
                    state.owners.filter_mut().email = val;
                    state.owners.refresh();
                    sync_owners_to_window(&window, &state.owners);
                }
                ActiveFilterPopup::Vehicles(VehiclesSortColumn::Featured) => {
                    state.vehicles.filter_mut().featured = val;
                    state.vehicles.refresh();
                    sync_vehicles_to_window(&window, &state.vehicles);
                }
                ActiveFilterPopup::Vehicles(VehiclesSortColumn::Member) => {
                    state.vehicles.filter_mut().member = val;
                    state.vehicles.refresh();
                    sync_vehicles_to_window(&window, &state.vehicles);
                }
                ActiveFilterPopup::Vehicles(VehiclesSortColumn::Phone) => {
                    state.vehicles.filter_mut().phone = val;
                    state.vehicles.refresh();
                    sync_vehicles_to_window(&window, &state.vehicles);
                }
                ActiveFilterPopup::Vendors(VendorsSortColumn::Phone) => {
                    state.vendors.filter_mut().phone = val;
                    state.vendors.refresh();
                    sync_vendors_to_window(&window, &state.vendors);
                }
                ActiveFilterPopup::Shirts(TShirtsSortColumn::Phone) => {
                    state.tshirts.filter_mut().phone = val;
                    state.tshirts.refresh();
                    sync_tshirts_to_window(&window, &state.tshirts);
                }
                _ => return,
            }
            window.set_filter_yes_no_value(val.index());
        });
    }

    {
        let window_weak = window.as_weak();
        let tables = tables.clone();
        let active_filter_popup = active_filter_popup.clone();
        window.on_filter_amt_due_selected(move |value_idx| {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            if !window.get_filter_popup_visible() {
                return;
            }
            let Some(target) = *active_filter_popup.borrow() else {
                return;
            };
            let val = AmtDueFilter::from_index(value_idx);
            let mut state = tables.borrow_mut();
            match target {
                ActiveFilterPopup::Owners(OwnersSortColumn::AmtDue) => {
                    state.owners.filter_mut().amt_due = val;
                    state.owners.refresh();
                    sync_owners_to_window(&window, &state.owners);
                }
                ActiveFilterPopup::Vendors(VendorsSortColumn::AmtDue) => {
                    state.vendors.filter_mut().amt_due = val;
                    state.vendors.refresh();
                    sync_vendors_to_window(&window, &state.vendors);
                }
                ActiveFilterPopup::Shirts(TShirtsSortColumn::AmtDue) => {
                    state.tshirts.filter_mut().amt_due = val;
                    state.tshirts.refresh();
                    sync_tshirts_to_window(&window, &state.tshirts);
                }
                _ => return,
            }
            window.set_filter_amt_due_value(val.index());
        });
    }

    {
        let window_weak = window.as_weak();
        let tables = tables.clone();
        window.on_filter_year_min_edited(move |raw| {
            let sanitized = sanitize_year_input(&raw);
            let parsed = parse_year_bound(&sanitized);
            let mut state = tables.borrow_mut();
            state.vehicles.filter_mut().year.min = parsed;
            state.vehicles.refresh();
            if let Some(window) = window_weak.upgrade() {
                window.set_filter_year_min_text(sanitized.into());
                sync_vehicles_to_window(&window, &state.vehicles);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let tables = tables.clone();
        window.on_filter_year_max_edited(move |raw| {
            let sanitized = sanitize_year_input(&raw);
            let parsed = parse_year_bound(&sanitized);
            let mut state = tables.borrow_mut();
            state.vehicles.filter_mut().year.max = parsed;
            state.vehicles.refresh();
            if let Some(window) = window_weak.upgrade() {
                window.set_filter_year_max_text(sanitized.into());
                sync_vehicles_to_window(&window, &state.vehicles);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let tables = tables.clone();
        let active_filter_popup = active_filter_popup.clone();
        window.on_filter_multi_toggled(move |idx, selected| {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            if !window.get_filter_popup_visible() {
                return;
            }
            let Some(target) = *active_filter_popup.borrow() else {
                return;
            };
            if idx < 0 {
                return;
            }
            let mut state = tables.borrow_mut();
            match target {
                ActiveFilterPopup::Vehicles(VehiclesSortColumn::Make) => {
                    let options = state.vehicles.available_makes();
                    let Some(label) = options.get(idx as usize) else {
                        return;
                    };
                    state
                        .vehicles
                        .filter_mut()
                        .make
                        .set_selected(label, selected);
                    state.vehicles.refresh();
                    sync_vehicles_to_window(&window, &state.vehicles);
                    sync_filter_popup_contents(&window, &state, target);
                }
                ActiveFilterPopup::Vehicles(VehiclesSortColumn::Model) => {
                    let options = state.vehicles.available_models();
                    let Some(label) = options.get(idx as usize) else {
                        return;
                    };
                    state
                        .vehicles
                        .filter_mut()
                        .model
                        .set_selected(label, selected);
                    state.vehicles.refresh();
                    sync_vehicles_to_window(&window, &state.vehicles);
                    sync_filter_popup_contents(&window, &state, target);
                }
                _ => {}
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let tables = tables.clone();
        let active_filter_popup = active_filter_popup.clone();
        window.on_filter_reset_clicked(move || {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            if !window.get_filter_popup_visible() {
                return;
            }
            let Some(target) = *active_filter_popup.borrow() else {
                return;
            };
            let mut state = tables.borrow_mut();
            match target {
                ActiveFilterPopup::Owners(col) => {
                    state.owners.filter_mut().clear_column(col);
                    state.owners.refresh();
                    sync_owners_to_window(&window, &state.owners);
                }
                ActiveFilterPopup::Vehicles(col) => {
                    state.vehicles.filter_mut().clear_column(col);
                    state.vehicles.refresh();
                    sync_vehicles_to_window(&window, &state.vehicles);
                }
                ActiveFilterPopup::Vendors(col) => {
                    state.vendors.filter_mut().clear_column(col);
                    state.vendors.refresh();
                    sync_vendors_to_window(&window, &state.vendors);
                }
                ActiveFilterPopup::Shirts(col) => {
                    state.tshirts.filter_mut().clear_column(col);
                    state.tshirts.refresh();
                    sync_tshirts_to_window(&window, &state.tshirts);
                }
            }
            sync_filter_popup_contents(&window, &state, target);
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let dialogs = dialogs.clone();
        let tables = tables.clone();
        window.on_print_report_requested(move |index| {
            let Some(kind) = ReportKind::from_index(index) else {
                return;
            };
            let (sort, filter) = {
                let state = tables.borrow();
                match kind {
                    ReportKind::RegisteredOwners => (
                        ReportSort::Owners(
                            state.owners.sort_column(),
                            state.owners.sort_direction(),
                        ),
                        ReportFilter::Owners(state.owners.filter().clone()),
                    ),
                    ReportKind::RegisteredVehicles => (
                        ReportSort::Vehicles(
                            state.vehicles.sort_column(),
                            state.vehicles.sort_direction(),
                        ),
                        ReportFilter::Vehicles(state.vehicles.filter().clone()),
                    ),
                    ReportKind::RegisteredVendors => (
                        ReportSort::Vendors(
                            state.vendors.sort_column(),
                            state.vendors.sort_direction(),
                        ),
                        ReportFilter::Vendors(state.vendors.filter().clone()),
                    ),
                    ReportKind::TShirtsOrdered => (
                        ReportSort::Shirts(
                            state.tshirts.sort_column(),
                            state.tshirts.sort_direction(),
                        ),
                        ReportFilter::Shirts(state.tshirts.filter().clone()),
                    ),
                }
            };
            let borrow = active_db.borrow();
            let Some(db) = borrow.as_ref() else {
                return;
            };
            let config = match get_show_config(db) {
                Ok(cfg) => cfg,
                Err(err) => {
                    dialogs.show_error(&format!("Could not load show details: {err}"));
                    return;
                }
            };
            let regs = match list_people(db) {
                Ok(people) => people,
                Err(err) => {
                    dialogs.show_error(&format!("Could not load registrations: {err}"));
                    return;
                }
            };
            drop(borrow);

            let Some(table) = build_report_table_sorted_filtered(
                &config,
                &regs,
                LocalDateTime::now_local(),
                sort,
                &filter,
            ) else {
                let mut state = tables.borrow_mut();
                state.set_from_registrations(&regs);
                if let Some(window) = window_weak.upgrade() {
                    sync_all_tables_to_window(&window, &state);
                }
                return;
            };

            let paginated = paginate_report(&table, PageSpec::US_LETTER_PORTRAIT);
            if let Err(err) = dialogs.print_report(&paginated) {
                dialogs.show_error(&err);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let dialogs = dialogs.clone();
        window.on_print_cards_requested(move || {
            let selection = window_weak
                .upgrade()
                .and_then(|w| CardSelection::from_index(w.get_cards_selection_index()))
                .unwrap_or(CardSelection::All);

            let borrow = active_db.borrow();
            let Some(db) = borrow.as_ref() else {
                return;
            };
            let config = match get_show_config(db) {
                Ok(cfg) => cfg,
                Err(err) => {
                    dialogs.show_error(&format!("Could not load show details: {err}"));
                    return;
                }
            };
            let regs = match list_people(db) {
                Ok(people) => people,
                Err(err) => {
                    dialogs.show_error(&format!("Could not load registrations: {err}"));
                    return;
                }
            };
            drop(borrow);

            let deck = build_windshield_cards(&config, &regs, selection);
            if deck.cards.is_empty() {
                if let Some(window) = window_weak.upgrade() {
                    show_error_modal_titled(
                        &window,
                        "No Cards to Print",
                        "There are no matching cards to print.".to_string(),
                    );
                }
                return;
            }

            if let Err(err) = dialogs.print_cards(&deck) {
                dialogs.show_error(&err);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let dialogs = dialogs.clone();
        window.on_export_vehicles_csv_requested(move || {
            let regs_result = {
                let borrow = active_db.borrow();
                let Some(db) = borrow.as_ref() else {
                    return;
                };
                list_people(db)
            };
            let regs = match regs_result {
                Ok(people) => people,
                Err(err) => {
                    dialogs.show_error(&format!("Could not load registrations: {err}"));
                    return;
                }
            };

            if count_registered_vehicles(&regs) == 0 {
                if let Some(window) = window_weak.upgrade() {
                    show_error_modal_titled(
                        &window,
                        "No Registered Vehicles",
                        "There are no registered vehicles to export.".to_string(),
                    );
                }
                return;
            }

            let filters = csv_file_filters();
            let Some(target_path) = dialogs.save_csv_file(&filters, DEFAULT_VEHICLES_CSV_FILENAME)
            else {
                return;
            };

            match write_vehicles_csv_file(&target_path, &regs) {
                Ok((_resolved, count)) => {
                    if let Some(window) = window_weak.upgrade() {
                        show_error_modal_titled(
                            &window,
                            "Export Complete",
                            format!("Successfully exported {count} records."),
                        );
                    }
                }
                Err(err) => {
                    dialogs.show_error(&err);
                }
            }
        });
    }

    let import_session: Rc<RefCell<Option<CsvImportSession>>> = Rc::new(RefCell::new(None));

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let tables = tables.clone();
        let form_state = form_state.clone();
        let dialogs = dialogs.clone();
        let import_session = import_session.clone();
        window.on_import_vehicles_csv_requested(move || {
            let filters = csv_file_filters();
            let Some(source_path) = dialogs.open_csv_file(&filters) else {
                return;
            };

            let rows = match read_vehicles_csv_file(&source_path) {
                Ok(r) => r,
                Err(CsvImportError::Io(msg)) => {
                    dialogs.show_error(&msg);
                    return;
                }
                Err(err) => {
                    if let Some(window) = window_weak.upgrade() {
                        show_error_modal_titled(&window, "Import Error", err.to_string());
                    }
                    return;
                }
            };

            if rows.is_empty() {
                if let Some(window) = window_weak.upgrade() {
                    show_error_modal_titled(
                        &window,
                        "No Registration Rows",
                        "The selected CSV file contains no registration rows to import."
                            .to_string(),
                    );
                }
                return;
            }

            let existing_regs_result = {
                let borrow = active_db.borrow();
                let Some(db) = borrow.as_ref() else {
                    return;
                };
                list_people(db)
            };
            let existing_regs = match existing_regs_result {
                Ok(people) => people,
                Err(err) => {
                    dialogs.show_error(&format!("Could not load registrations: {err}"));
                    return;
                }
            };

            *import_session.borrow_mut() = Some(CsvImportSession::new(rows, existing_regs));
            if let Some(window) = window_weak.upgrade() {
                advance_or_commit_csv_import(
                    &window,
                    &active_db,
                    &tables,
                    &form_state,
                    &dialogs,
                    &import_session,
                );
            }
        });
    }

    let make_resolve_handler = |resolution: ConflictResolution| {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let tables = tables.clone();
        let form_state = form_state.clone();
        let dialogs = dialogs.clone();
        let import_session = import_session.clone();
        move || {
            if let Some(session) = import_session.borrow_mut().as_mut() {
                session.resolve_current(resolution);
            }
            if let Some(window) = window_weak.upgrade() {
                advance_or_commit_csv_import(
                    &window,
                    &active_db,
                    &tables,
                    &form_state,
                    &dialogs,
                    &import_session,
                );
            }
        }
    };
    window.on_import_conflict_use_imported(make_resolve_handler(ConflictResolution::UseImported));
    window.on_import_conflict_use_existing(make_resolve_handler(ConflictResolution::UseExisting));
    window.on_import_conflict_keep_both(make_resolve_handler(ConflictResolution::KeepBoth));
    window.on_import_conflict_skip_import(make_resolve_handler(ConflictResolution::SkipImport));

    {
        let window_weak = window.as_weak();
        let import_session = import_session.clone();
        window.on_import_conflict_prev_candidate(move || {
            let conflict = {
                let mut borrow = import_session.borrow_mut();
                let Some(session) = borrow.as_mut() else {
                    return;
                };
                session.step_candidate(-1);
                session.current_conflict()
            };
            if let (Some(window), Some(c)) = (window_weak.upgrade(), conflict) {
                sync_import_conflict_to_window(&window, &c);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let import_session = import_session.clone();
        window.on_import_conflict_next_candidate(move || {
            let conflict = {
                let mut borrow = import_session.borrow_mut();
                let Some(session) = borrow.as_mut() else {
                    return;
                };
                session.step_candidate(1);
                session.current_conflict()
            };
            if let (Some(window), Some(c)) = (window_weak.upgrade(), conflict) {
                sync_import_conflict_to_window(&window, &c);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let import_session = import_session.clone();
        window.on_import_conflict_cancel(move || {
            *import_session.borrow_mut() = None;
            if let Some(window) = window_weak.upgrade() {
                hide_import_conflict(&window);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        window.on_about_view_license_clicked(move || {
            if let Some(window) = window_weak.upgrade() {
                clear_tooltip(&window);
                window.set_license_modal_visible(true);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        window.on_license_modal_dismissed(move || {
            if let Some(window) = window_weak.upgrade() {
                clear_tooltip(&window);
                window.set_license_modal_visible(false);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let dialogs = dialogs.clone();
        window.on_about_releases_link_clicked(move || {
            if let Err(err) = dialogs.open_url(RELEASES_URL)
                && let Some(window) = window_weak.upgrade()
            {
                show_error_modal_titled(
                    &window,
                    "Unable to Open Link",
                    format!("Could not open {RELEASES_URL} in your default web browser: {err}"),
                );
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let dialogs = dialogs.clone();
        window.on_about_issues_link_clicked(move || {
            if let Err(err) = dialogs.open_url(ISSUES_URL)
                && let Some(window) = window_weak.upgrade()
            {
                show_error_modal_titled(
                    &window,
                    "Unable to Open Link",
                    format!("Could not open {ISSUES_URL} in your default web browser: {err}"),
                );
            }
        });
    }

    {
        let on_exit = on_exit.clone();
        window.on_exit_clicked(move || {
            on_exit();
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let pending_action = pending_action.clone();
        let on_exit = on_exit.clone();
        window.window().on_close_requested(move || {
            if let Some(window) = window_weak.upgrade()
                && (window.get_error_modal_visible()
                    || window.get_license_modal_visible()
                    || window.get_unsaved_modal_visible()
                    || window.get_date_picker_visible()
                    || window.get_person_dialog_visible()
                    || window.get_person_delete_confirm_visible()
                    || window.get_import_conflict_visible())
            {
                return slint::CloseRequestResponse::KeepWindowShown;
            }
            if active_db.borrow().is_some() && form_state.borrow().is_dirty() {
                *pending_action.borrow_mut() = Some(PendingLeaveAction::Exit);
                if let Some(window) = window_weak.upgrade() {
                    clear_tooltip(&window);
                    window.set_unsaved_modal_visible(true);
                }
                slint::CloseRequestResponse::KeepWindowShown
            } else {
                on_exit();
                slint::CloseRequestResponse::HideWindow
            }
        });
    }

    AppController { active_db }
}
