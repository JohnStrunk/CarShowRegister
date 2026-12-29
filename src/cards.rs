//! Pure windshield card building, selection, deduplication, ordering, and
//! PDF 1.4 landscape vector generation.

use std::collections::HashSet;
use std::fmt::Write as _;

use crate::registration::{PersonRegistration, ShowConfig};
use crate::reports::{
    DEFAULT_MARGIN_PT, PageSpec, US_LETTER_HEIGHT_PT, US_LETTER_WIDTH_PT, pdf_escape_winansi,
};

/// Standard US Letter landscape width in PostScript points (`11.0"`).
pub const US_LETTER_LANDSCAPE_WIDTH_PT: f32 = US_LETTER_HEIGHT_PT;
/// Standard US Letter landscape height in PostScript points (`8.5"`).
pub const US_LETTER_LANDSCAPE_HEIGHT_PT: f32 = US_LETTER_WIDTH_PT;
/// Page margin on all four sides for windshield cards in PostScript points (`0.5"`).
pub const CARDS_MARGIN_PT: f32 = DEFAULT_MARGIN_PT;

/// Text displayed inside the registration box on member vehicle cards.
pub const DO_NOT_JUDGE_TEXT: &str = "Do Not Judge";
/// Text displayed below the registration box on member vehicle cards.
pub const MEMBER_VEHICLE_TEXT: &str = "Member Vehicle";
/// Heading text inside the registration number box.
pub const REGISTRATION_BOX_HEADING: &str = "REGISTRATION NUMBER";

/// Card-layout geometry constants in top-down PostScript points (`792 × 612`),
/// using `0.5"` (`36 pt`) margins on all four sides (`x = 36..756`, `y = 36..576`).
pub mod layout {
    /// Horizontal start of the show title (left margin).
    pub const TITLE_X_PT: f32 = 36.0;
    /// Baseline Y of the show title (measured from top edge; top of 36 pt glyphs at 36 pt margin).
    pub const TITLE_BASELINE_Y_PT: f32 = 65.0;
    /// Default font size for the show title.
    pub const TITLE_FONT_SIZE_PT: f32 = 36.0;
    /// Maximum width available for the show title (`756 - 36`).
    pub const TITLE_MAX_WIDTH_PT: f32 = 720.0;

    /// Left edge of the registration number box.
    pub const BOX_LEFT_PT: f32 = 422.0;
    /// Right edge of the registration number box (right margin).
    pub const BOX_RIGHT_PT: f32 = 756.0;
    /// Top edge of the registration number box (measured from top edge).
    pub const BOX_TOP_PT: f32 = 156.0;
    /// Bottom edge of the registration number box (measured from top edge).
    pub const BOX_BOTTOM_PT: f32 = 322.0;
    /// Stroke width of the registration box border.
    pub const BOX_BORDER_PT: f32 = 0.75;

    /// Font size for the `REGISTRATION NUMBER` heading.
    pub const BOX_HEADING_FONT_SIZE_PT: f32 = 12.0;
    /// Baseline Y of the `REGISTRATION NUMBER` heading (from top edge).
    pub const BOX_HEADING_BASELINE_Y_PT: f32 = 178.0;

    /// Default font size for the car number inside the box.
    pub const CAR_NUMBER_FONT_SIZE_PT: f32 = 48.0;
    /// Baseline Y of the car number when `Do Not Judge` is shown (from top edge).
    pub const CAR_NUMBER_BASELINE_Y_MEMBER_PT: f32 = 250.0;
    /// Baseline Y of the car number when `Do Not Judge` is omitted (from top edge).
    pub const CAR_NUMBER_BASELINE_Y_STD_PT: f32 = 268.0;
    /// Maximum width available for the car number inside the box.
    pub const CAR_NUMBER_MAX_WIDTH_PT: f32 = 304.0;

    /// Default font size for `Do Not Judge` inside the box.
    pub const DO_NOT_JUDGE_FONT_SIZE_PT: f32 = 26.0;
    /// Baseline Y of `Do Not Judge` (from top edge).
    pub const DO_NOT_JUDGE_BASELINE_Y_PT: f32 = 304.0;

    /// Default font size for `Member Vehicle` below the box.
    pub const MEMBER_BANNER_FONT_SIZE_PT: f32 = 30.0;
    /// Center X of `Member Vehicle` (horizontally centered on 792 pt US Letter landscape page).
    pub const MEMBER_BANNER_CENTER_X_PT: f32 = 396.0;
    /// Baseline Y of `Member Vehicle` (from top edge).
    pub const MEMBER_BANNER_BASELINE_Y_PT: f32 = 376.0;

    /// Left edge of the rotated (90° CCW) owner name (left margin).
    pub const OWNER_NAME_LEFT_X_PT: f32 = 36.0;
    /// Bottom start Y of the rotated owner name (from top edge; bottom margin).
    pub const OWNER_NAME_BOTTOM_Y_PT: f32 = 576.0;
    /// Maximum vertical span for the rotated owner name.
    pub const OWNER_NAME_MAX_SPAN_PT: f32 = 480.0;
    /// Default font size for the rotated owner name.
    pub const OWNER_NAME_FONT_SIZE_PT: f32 = 34.0;

    /// Left edge of the field labels at the bottom of the card.
    pub const FIELD_LABEL_X_PT: f32 = 180.0;
    /// Right edge of the underlines at the bottom of the card (right margin).
    pub const FIELD_LINE_END_X_PT: f32 = 756.0;
    /// Font size for `YEAR/MAKE:`, `MODEL:`, and `CITY:` labels.
    pub const FIELD_LABEL_FONT_SIZE_PT: f32 = 16.0;
    /// Default font size for field values above the underlines.
    pub const FIELD_VALUE_FONT_SIZE_PT: f32 = 24.0;
    /// Underline stroke thickness.
    pub const FIELD_LINE_WIDTH_PT: f32 = 0.6;
    /// Vertical offset of field value baseline above its underline.
    pub const FIELD_VALUE_GAP_PT: f32 = 5.0;
    /// Horizontal gap between label and start of underline.
    pub const FIELD_LABEL_GAP_PT: f32 = 10.0;

    /// Baseline Y of `YEAR/MAKE:` (from top edge).
    pub const YEAR_MAKE_Y_PT: f32 = 488.0;
    /// Start X of the `YEAR/MAKE:` underline.
    pub const YEAR_MAKE_LINE_START_X_PT: f32 = 296.0;
    /// Baseline Y of `MODEL:` (from top edge).
    pub const MODEL_Y_PT: f32 = 532.0;
    /// Start X of the `MODEL:` underline.
    pub const MODEL_LINE_START_X_PT: f32 = 258.0;
    /// Baseline Y of `CITY:` (from top edge; bottom margin).
    pub const CITY_Y_PT: f32 = 576.0;
    /// Start X of the `CITY:` underline.
    pub const CITY_LINE_START_X_PT: f32 = 236.0;

    /// Minimum font size used when auto-scaling long values to fit.
    pub const MIN_FONT_SIZE_PT: f32 = 8.0;
}

/// Filter selection available in the Cards tab dropdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CardSelection {
    /// One blank card first, followed by all registered vehicles in ascending car-number order.
    #[default]
    All,
    /// One blank card only.
    Blank,
    /// All featured vehicles (each printed once) in ascending car-number order.
    FeaturedOnly,
    /// All vehicles owned by club members (each printed once) in ascending car-number order.
    MemberOnly,
}

impl CardSelection {
    /// All selections in the exact dropdown order.
    pub const ALL: [Self; 4] = [Self::All, Self::Blank, Self::FeaturedOnly, Self::MemberOnly];

    /// Zero-based dropdown index.
    pub const fn index(self) -> i32 {
        match self {
            Self::All => 0,
            Self::Blank => 1,
            Self::FeaturedOnly => 2,
            Self::MemberOnly => 3,
        }
    }

    /// Resolves a zero-based dropdown index into a `CardSelection`.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::All),
            1 => Some(Self::Blank),
            2 => Some(Self::FeaturedOnly),
            3 => Some(Self::MemberOnly),
            _ => None,
        }
    }

    /// Human-readable dropdown label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Blank => "Blank",
            Self::FeaturedOnly => "Featured Only",
            Self::MemberOnly => "Member Only",
        }
    }
}

/// One printable windshield card occupying a single US Letter landscape page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindshieldCard {
    /// Optional show title; `None` when unset or whitespace-only.
    pub show_name: Option<String>,
    /// True for the blank hand-fill card.
    pub is_blank: bool,
    /// Assigned vehicle car number (`None` on blank cards).
    pub car_number: Option<i64>,
    /// Formatted owner name (`Last, First`; `None` on blank cards).
    pub person_name: Option<String>,
    /// Formatted `YYYY/Make` string (`None` on blank cards).
    pub year_make: Option<String>,
    /// Vehicle model string (`None` on blank cards).
    pub model: Option<String>,
    /// Formatted `City, ST` string (`None` on blank cards).
    pub city_state: Option<String>,
    /// True when the owning person is a club member (always false on blank cards).
    pub is_member: bool,
}

impl WindshieldCard {
    /// Returns true if this card displays member-only markings (`Do Not Judge` and `Member Vehicle`).
    pub const fn show_member_text(&self) -> bool {
        !self.is_blank && self.is_member
    }

    /// Returns the text displayed inside the registration box on member vehicle cards.
    pub const fn registration_box_note(&self) -> Option<&'static str> {
        if self.show_member_text() {
            Some(DO_NOT_JUDGE_TEXT)
        } else {
            None
        }
    }

    /// Returns the text displayed below the registration box on member vehicle cards.
    pub const fn member_banner(&self) -> Option<&'static str> {
        if self.show_member_text() {
            Some(MEMBER_VEHICLE_TEXT)
        } else {
            None
        }
    }
}

/// Ordered collection of windshield cards ready for native printing or PDF rendering.
#[derive(Debug, Clone, PartialEq)]
pub struct WindshieldCardDeck {
    pub title: String,
    pub selection: CardSelection,
    pub page_spec: PageSpec,
    pub cards: Vec<WindshieldCard>,
}

/// Builds a deduplicated, ordered windshield card deck for the selected filter.
pub fn build_windshield_cards(
    config: &ShowConfig,
    registrations: &[PersonRegistration],
    selection: CardSelection,
) -> WindshieldCardDeck {
    let show_name = config
        .info
        .show_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let mut cards = Vec::new();
    if matches!(selection, CardSelection::All | CardSelection::Blank) {
        cards.push(WindshieldCard {
            show_name: show_name.clone(),
            is_blank: true,
            car_number: None,
            person_name: None,
            year_make: None,
            model: None,
            city_state: None,
            is_member: false,
        });
    }

    if !matches!(selection, CardSelection::Blank) {
        let mut candidates = Vec::new();
        for reg in registrations {
            let is_member = reg.person.is_club_member;
            for vehicle in &reg.vehicles {
                let include = match selection {
                    CardSelection::All => true,
                    CardSelection::Blank => false,
                    CardSelection::FeaturedOnly => vehicle.is_featured,
                    CardSelection::MemberOnly => is_member,
                };
                if include {
                    candidates.push((vehicle.car_number, vehicle.id, reg, vehicle));
                }
            }
        }

        candidates.sort_by_key(|(car_num, vehicle_id, _, _)| (*car_num, *vehicle_id));

        let mut seen_car_numbers = HashSet::new();
        for (car_num, _, reg, vehicle) in candidates {
            if !seen_car_numbers.insert(car_num) {
                continue;
            }
            cards.push(WindshieldCard {
                show_name: show_name.clone(),
                is_blank: false,
                car_number: Some(car_num),
                person_name: Some(format!(
                    "{}, {}",
                    reg.person.last_name, reg.person.first_name
                )),
                year_make: Some(format!("{}/{}", vehicle.year, vehicle.make)),
                model: Some(vehicle.model.clone()),
                city_state: Some(format!("{}, {}", reg.person.city, reg.person.state)),
                is_member: reg.person.is_club_member,
            });
        }
    }

    WindshieldCardDeck {
        title: format!("Windshield Cards ({})", selection.label()),
        selection,
        page_spec: PageSpec::US_LETTER_LANDSCAPE,
        cards,
    }
}

/// Estimates the rendered width in points of a Times/Times-Bold string.
pub fn estimate_serif_width_pt(text: &str, font_size_pt: f32, bold: bool) -> f32 {
    let units: f32 = text
        .chars()
        .map(|ch| match ch {
            'i' | 'l' | 'I' | '.' | ',' | ':' | ';' | '!' | '\'' | '|' => 0.28,
            'f' | 'j' | 'r' | 't' | '(' | ')' | '[' | ']' | '-' | ' ' => 0.34,
            'm' | 'w' | 'M' | 'W' => 0.80,
            'A'..='Z' => 0.67,
            '0'..='9' => 0.50,
            '/' => 0.30,
            _ => 0.49,
        })
        .sum();
    let bold_factor = if bold { 1.05 } else { 1.0 };
    units * font_size_pt * bold_factor
}

/// Scales `base_pt` down (not below `MIN_FONT_SIZE_PT`) so `text` fits within `max_width_pt`.
pub fn fit_serif_font_size_pt(text: &str, base_pt: f32, max_width_pt: f32, bold: bool) -> f32 {
    if text.is_empty() || max_width_pt <= 0.0 {
        return base_pt;
    }
    let width = estimate_serif_width_pt(text, base_pt, bold);
    if width <= max_width_pt {
        base_pt
    } else {
        (base_pt * (max_width_pt / width)).max(layout::MIN_FONT_SIZE_PT)
    }
}

fn pdf_y(top_y_pt: f32, page_height_pt: f32) -> f32 {
    page_height_pt - top_y_pt
}

fn emit_pdf_text_at(
    stream: &mut String,
    font_key: &str,
    font_size: f32,
    x: f32,
    y: f32,
    text: &str,
) {
    if text.is_empty() {
        return;
    }
    let escaped = pdf_escape_winansi(text);
    let _ = writeln!(
        stream,
        "BT /{font_key} {font_size:.2} Tf {x:.2} {y:.2} Td ({escaped}) Tj ET"
    );
}

fn emit_pdf_text_rotated_ccw90(
    stream: &mut String,
    font_key: &str,
    font_size: f32,
    x: f32,
    y: f32,
    text: &str,
) {
    if text.is_empty() {
        return;
    }
    let escaped = pdf_escape_winansi(text);
    let _ = writeln!(
        stream,
        "BT /{font_key} {font_size:.2} Tf 0 1 -1 0 {x:.2} {y:.2} Tm ({escaped}) Tj ET"
    );
}

fn build_card_content_stream(card: &WindshieldCard, spec: PageSpec) -> String {
    let mut s = String::with_capacity(2048);
    let h = spec.height_pt;

    s.push_str("0 0 0 rg\n0 0 0 RG\n");

    // 1. Optional show title (top-left, bold serif)
    if let Some(ref show_name) = card.show_name {
        let size = fit_serif_font_size_pt(
            show_name,
            layout::TITLE_FONT_SIZE_PT,
            layout::TITLE_MAX_WIDTH_PT,
            true,
        );
        emit_pdf_text_at(
            &mut s,
            "F2",
            size,
            layout::TITLE_X_PT,
            pdf_y(layout::TITLE_BASELINE_Y_PT, h),
            show_name,
        );
    }

    // 2. Registration number box (upper right)
    let box_x = layout::BOX_LEFT_PT;
    let box_w = layout::BOX_RIGHT_PT - layout::BOX_LEFT_PT;
    let box_h = layout::BOX_BOTTOM_PT - layout::BOX_TOP_PT;
    let box_bottom_pdf = pdf_y(layout::BOX_BOTTOM_PT, h);
    let _ = writeln!(
        s,
        "{:.2} w {box_x:.2} {box_bottom_pdf:.2} {box_w:.2} {box_h:.2} re S",
        layout::BOX_BORDER_PT
    );

    let box_center_x = (layout::BOX_LEFT_PT + layout::BOX_RIGHT_PT) * 0.5;
    let heading_w = estimate_serif_width_pt(
        REGISTRATION_BOX_HEADING,
        layout::BOX_HEADING_FONT_SIZE_PT,
        true,
    );
    emit_pdf_text_at(
        &mut s,
        "F2",
        layout::BOX_HEADING_FONT_SIZE_PT,
        box_center_x - heading_w * 0.5,
        pdf_y(layout::BOX_HEADING_BASELINE_Y_PT, h),
        REGISTRATION_BOX_HEADING,
    );

    // 3. Vehicle car number inside the box
    if let Some(car_number) = card.car_number {
        let car_str = car_number.to_string();
        let car_size = fit_serif_font_size_pt(
            &car_str,
            layout::CAR_NUMBER_FONT_SIZE_PT,
            layout::CAR_NUMBER_MAX_WIDTH_PT,
            false,
        );
        let car_w = estimate_serif_width_pt(&car_str, car_size, false);
        let car_y_top = if card.show_member_text() {
            layout::CAR_NUMBER_BASELINE_Y_MEMBER_PT
        } else {
            layout::CAR_NUMBER_BASELINE_Y_STD_PT
        };
        emit_pdf_text_at(
            &mut s,
            "F1",
            car_size,
            box_center_x - car_w * 0.5,
            pdf_y(car_y_top, h),
            &car_str,
        );
    }

    // 4. Member markings (`Do Not Judge` inside box, `Member Vehicle` below box)
    if let Some(note) = card.registration_box_note() {
        let note_size = fit_serif_font_size_pt(
            note,
            layout::DO_NOT_JUDGE_FONT_SIZE_PT,
            layout::CAR_NUMBER_MAX_WIDTH_PT,
            true,
        );
        let note_w = estimate_serif_width_pt(note, note_size, true);
        emit_pdf_text_at(
            &mut s,
            "F2",
            note_size,
            box_center_x - note_w * 0.5,
            pdf_y(layout::DO_NOT_JUDGE_BASELINE_Y_PT, h),
            note,
        );
    }

    if let Some(banner) = card.member_banner() {
        let banner_size = layout::MEMBER_BANNER_FONT_SIZE_PT;
        let banner_w = estimate_serif_width_pt(banner, banner_size, true);
        emit_pdf_text_at(
            &mut s,
            "F2",
            banner_size,
            layout::MEMBER_BANNER_CENTER_X_PT - banner_w * 0.5,
            pdf_y(layout::MEMBER_BANNER_BASELINE_Y_PT, h),
            banner,
        );
    }

    // 5. Rotated owner name starting at the lower-left 0.5" margin (vehicle cards only)
    if let Some(ref owner) = card.person_name {
        let owner_size = fit_serif_font_size_pt(
            owner,
            layout::OWNER_NAME_FONT_SIZE_PT,
            layout::OWNER_NAME_MAX_SPAN_PT,
            false,
        );
        let baseline_x = layout::OWNER_NAME_LEFT_X_PT + owner_size * 0.72;
        let start_y_pdf = pdf_y(layout::OWNER_NAME_BOTTOM_Y_PT, h);
        emit_pdf_text_rotated_ccw90(&mut s, "F1", owner_size, baseline_x, start_y_pdf, owner);
    }

    // 6. Bottom labeled underlined fields
    let fields = [
        (
            "YEAR/MAKE:",
            layout::YEAR_MAKE_Y_PT,
            layout::YEAR_MAKE_LINE_START_X_PT,
            card.year_make.as_deref(),
        ),
        (
            "MODEL:",
            layout::MODEL_Y_PT,
            layout::MODEL_LINE_START_X_PT,
            card.model.as_deref(),
        ),
        (
            "CITY:",
            layout::CITY_Y_PT,
            layout::CITY_LINE_START_X_PT,
            card.city_state.as_deref(),
        ),
    ];

    for (label, y_top, line_start_x, value_opt) in fields {
        let y_pdf = pdf_y(y_top, h);
        emit_pdf_text_at(
            &mut s,
            "F2",
            layout::FIELD_LABEL_FONT_SIZE_PT,
            layout::FIELD_LABEL_X_PT,
            y_pdf,
            label,
        );
        let _ = writeln!(
            s,
            "{:.2} w {line_start_x:.2} {y_pdf:.2} m {:.2} {y_pdf:.2} l S",
            layout::FIELD_LINE_WIDTH_PT,
            layout::FIELD_LINE_END_X_PT
        );
        if let Some(value) = value_opt {
            let max_w = layout::FIELD_LINE_END_X_PT - line_start_x - 8.0;
            let val_size =
                fit_serif_font_size_pt(value, layout::FIELD_VALUE_FONT_SIZE_PT, max_w, false);
            emit_pdf_text_at(
                &mut s,
                "F1",
                val_size,
                line_start_x + 4.0,
                y_pdf + layout::FIELD_VALUE_GAP_PT,
                value,
            );
        }
    }

    s
}

/// Renders a `WindshieldCardDeck` into a standalone PDF 1.4 byte vector
/// with one US Letter landscape page per card.
pub fn render_cards_pdf(deck: &WindshieldCardDeck) -> Vec<u8> {
    let mut pdf = Vec::<u8>::new();
    let mut offsets: Vec<usize> = vec![0];

    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let push_obj = |pdf: &mut Vec<u8>, offsets: &mut Vec<usize>, id: usize, body: &[u8]| {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    };

    let page_count = deck.cards.len();
    let page_ids: Vec<usize> = (0..page_count).map(|i| 5 + i * 2).collect();

    // 1: Catalog, 2: Pages, 3: Times-Roman (/F1), 4: Times-Bold (/F2)
    push_obj(
        &mut pdf,
        &mut offsets,
        1,
        b"<< /Type /Catalog /Pages 2 0 R >>",
    );

    let kids = page_ids
        .iter()
        .map(|id| format!("{id} 0 R"))
        .collect::<Vec<_>>()
        .join(" ");
    let pages_body = format!("<< /Type /Pages /Kids [{kids}] /Count {page_count} >>");
    push_obj(&mut pdf, &mut offsets, 2, pages_body.as_bytes());

    push_obj(
        &mut pdf,
        &mut offsets,
        3,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Times-Roman /Encoding /WinAnsiEncoding >>",
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        4,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Times-Bold /Encoding /WinAnsiEncoding >>",
    );

    let spec = deck.page_spec;
    for (idx, card) in deck.cards.iter().enumerate() {
        let page_id = 5 + idx * 2;
        let content_id = page_id + 1;
        let stream = build_card_content_stream(card, spec);
        let page_body = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] \
             /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> \
             /Contents {content_id} 0 R >>",
            spec.width_pt, spec.height_pt
        );
        push_obj(&mut pdf, &mut offsets, page_id, page_body.as_bytes());

        let content_body = format!("<< /Length {} >>\nstream\n{stream}endstream", stream.len());
        push_obj(&mut pdf, &mut offsets, content_id, content_body.as_bytes());
    }

    let xref_offset = pdf.len();
    let total_objects = offsets.len();
    pdf.extend_from_slice(format!("xref\n0 {total_objects}\n").as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets.iter().skip(1) {
        pdf.extend_from_slice(format!("{offset:010} 0000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {total_objects} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n"
        )
        .as_bytes(),
    );

    pdf
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registration::{Person, ShowInfo, ShowPrices, Vehicle};

    fn make_config(show_name: Option<&str>) -> ShowConfig {
        ShowConfig {
            info: ShowInfo {
                show_name: show_name.map(str::to_string),
                start_date: Some("2026-05-15".to_string()),
                end_date: Some("2026-05-15".to_string()),
            },
            prices: ShowPrices::default(),
        }
    }

    fn make_person(
        id: i64,
        first: &str,
        last: &str,
        city: &str,
        state: &str,
        is_member: bool,
        vehicles: Vec<Vehicle>,
    ) -> PersonRegistration {
        PersonRegistration {
            person: Person {
                id,
                first_name: first.to_string(),
                last_name: last.to_string(),
                street_address: "100 Main St".to_string(),
                city: city.to_string(),
                state: state.to_string(),
                zip: "32952".to_string(),
                phone: Some("3215550100".to_string()),
                email: None,
                is_club_member: is_member,
                fees_paid_cents: 0,
            },
            vehicles,
            vendor_booths: vec![],
            tshirt_orders: vec![],
            fees_due_cents: 0,
            refund_due_cents: 0,
        }
    }

    fn make_vehicle(
        id: i64,
        car_number: i64,
        year: i64,
        make: &str,
        model: &str,
        featured: bool,
    ) -> Vehicle {
        Vehicle {
            id,
            person_id: 1,
            car_number,
            year,
            make: make.to_string(),
            model: model.to_string(),
            is_featured: featured,
        }
    }

    fn sample_registrations() -> Vec<PersonRegistration> {
        vec![
            make_person(
                1,
                "Rolf",
                "Ahlgreen",
                "Merritt Island",
                "FL",
                true,
                vec![
                    make_vehicle(10, 12, 1962, "Volvo", "P210", true), // member + featured
                    make_vehicle(11, 3, 1965, "Ford", "Mustang", false), // member only
                ],
            ),
            make_person(
                2,
                "Jane",
                "Doe",
                "Cocoa",
                "FL",
                false,
                vec![
                    make_vehicle(12, 7, 1970, "Chevrolet", "Camaro", true), // featured non-member
                    make_vehicle(13, 1, 1957, "Buick", "Roadmaster", false), // regular non-member
                ],
            ),
        ]
    }

    #[test]
    fn selection_enum_round_trips() {
        for sel in CardSelection::ALL {
            assert_eq!(CardSelection::from_index(sel.index()), Some(sel));
            assert!(!sel.label().is_empty());
        }
        assert_eq!(CardSelection::from_index(-1), None);
        assert_eq!(CardSelection::from_index(4), None);
    }

    #[test]
    fn all_includes_blank_first_then_vehicles_ascending() {
        let deck = build_windshield_cards(
            &make_config(Some("2026 Celebration of Cars")),
            &sample_registrations(),
            CardSelection::All,
        );
        assert_eq!(deck.page_spec, PageSpec::US_LETTER_LANDSCAPE);
        assert_eq!(deck.cards.len(), 5);
        assert!(deck.cards[0].is_blank);
        assert!(!deck.cards[0].show_member_text());
        assert_eq!(
            deck.cards[1..]
                .iter()
                .map(|c| c.car_number)
                .collect::<Vec<_>>(),
            vec![Some(1), Some(3), Some(7), Some(12)]
        );
        // Member + featured vehicle (car 12) keeps member text.
        assert!(deck.cards[4].show_member_text());
        assert_eq!(
            deck.cards[4].registration_box_note(),
            Some(DO_NOT_JUDGE_TEXT)
        );
        assert_eq!(deck.cards[4].member_banner(), Some(MEMBER_VEHICLE_TEXT));
        // Non-member featured vehicle (car 7) has no member text.
        assert!(!deck.cards[3].show_member_text());
        assert_eq!(deck.cards[3].registration_box_note(), None);
        assert_eq!(deck.cards[3].member_banner(), None);
    }

    #[test]
    fn blank_featured_and_member_selections() {
        let regs = sample_registrations();
        let cfg = make_config(Some("2026 Celebration of Cars"));

        let blank = build_windshield_cards(&cfg, &regs, CardSelection::Blank);
        assert_eq!(blank.cards.len(), 1);
        assert!(blank.cards[0].is_blank);
        assert_eq!(blank.cards[0].person_name, None);
        assert_eq!(blank.cards[0].year_make, None);
        assert_eq!(blank.cards[0].model, None);
        assert_eq!(blank.cards[0].city_state, None);

        let featured = build_windshield_cards(&cfg, &regs, CardSelection::FeaturedOnly);
        assert_eq!(
            featured
                .cards
                .iter()
                .map(|c| c.car_number)
                .collect::<Vec<_>>(),
            vec![Some(7), Some(12)]
        );
        assert!(!featured.cards[0].show_member_text());
        assert!(featured.cards[1].show_member_text());

        let member = build_windshield_cards(&cfg, &regs, CardSelection::MemberOnly);
        assert_eq!(
            member
                .cards
                .iter()
                .map(|c| c.car_number)
                .collect::<Vec<_>>(),
            vec![Some(3), Some(12)]
        );
        assert!(member.cards.iter().all(|c| c.show_member_text()));
    }

    #[test]
    fn empty_matches_produce_empty_deck_for_filtered_modes() {
        let empty: Vec<PersonRegistration> = vec![];
        let cfg = make_config(None);

        assert_eq!(
            build_windshield_cards(&cfg, &empty, CardSelection::All)
                .cards
                .len(),
            1
        );
        assert_eq!(
            build_windshield_cards(&cfg, &empty, CardSelection::Blank)
                .cards
                .len(),
            1
        );
        assert!(
            build_windshield_cards(&cfg, &empty, CardSelection::FeaturedOnly)
                .cards
                .is_empty()
        );
        assert!(
            build_windshield_cards(&cfg, &empty, CardSelection::MemberOnly)
                .cards
                .is_empty()
        );
    }

    #[test]
    fn deduplicates_vehicles_with_same_car_number() {
        let mut regs = sample_registrations();
        regs[1]
            .vehicles
            .push(make_vehicle(99, 12, 1962, "Volvo", "P210", true));
        let deck = build_windshield_cards(
            &make_config(Some("Show")),
            &regs,
            CardSelection::FeaturedOnly,
        );
        let car_numbers: Vec<i64> = deck.cards.iter().filter_map(|c| c.car_number).collect();
        assert_eq!(car_numbers, vec![7, 12]);
    }

    #[test]
    fn unset_or_whitespace_show_name_is_omitted() {
        let regs = sample_registrations();
        let none_deck = build_windshield_cards(&make_config(None), &regs, CardSelection::Blank);
        assert_eq!(none_deck.cards[0].show_name, None);

        let ws_deck =
            build_windshield_cards(&make_config(Some("   ")), &regs, CardSelection::Blank);
        assert_eq!(ws_deck.cards[0].show_name, None);
    }

    #[test]
    fn pdf_renders_landscape_pages_and_expected_text() {
        let deck = build_windshield_cards(
            &make_config(Some("2026 Celebration of Cars")),
            &sample_registrations(),
            CardSelection::MemberOnly,
        );
        let pdf = render_cards_pdf(&deck);
        let text = String::from_utf8_lossy(&pdf);

        assert!(text.starts_with("%PDF-1.4\n"));
        assert!(text.contains("/Count 2"));
        assert!(text.contains("/MediaBox [0 0 792.00 612.00]"));
        assert!(text.contains("(2026 Celebration of Cars) Tj"));
        assert!(text.contains("(REGISTRATION NUMBER) Tj"));
        assert!(text.contains("(Do Not Judge) Tj"));
        assert!(text.contains("(Member Vehicle) Tj"));
        assert!(text.contains("(Ahlgreen, Rolf) Tj"));
        assert!(text.contains("0 1 -1 0 "));
        // Owner name begins at the 0.5" (36 pt) bottom margin.
        assert!(text.contains("36.00 Tm (Ahlgreen, Rolf) Tj"));
        // Member Vehicle is centered horizontally around 396 pt (half of 792 pt page width).
        let expected_banner_x = 396.0
            - estimate_serif_width_pt(
                MEMBER_VEHICLE_TEXT,
                layout::MEMBER_BANNER_FONT_SIZE_PT,
                true,
            ) * 0.5;
        let banner_needle = format!("{expected_banner_x:.2} ");
        assert!(
            text.contains(&banner_needle),
            "expected centered Member Vehicle x={expected_banner_x:.2} in PDF"
        );
        assert!(text.contains("(1962/Volvo) Tj"));
        assert!(text.contains("(P210) Tj"));
        assert!(text.contains("(Merritt Island, FL) Tj"));
        assert!(text.contains("%%EOF"));
    }

    #[test]
    fn pdf_blank_and_non_member_omit_member_text() {
        let regs = vec![make_person(
            2,
            "Jane",
            "Doe",
            "Cocoa",
            "FL",
            false,
            vec![make_vehicle(12, 7, 1970, "Chevrolet", "Camaro", true)],
        )];
        let deck = build_windshield_cards(&make_config(None), &regs, CardSelection::All);
        let pdf = render_cards_pdf(&deck);
        let text = String::from_utf8_lossy(&pdf);

        assert!(text.contains("/Count 2"));
        assert!(!text.contains("Do Not Judge"));
        assert!(!text.contains("Member Vehicle"));
        assert!(text.contains("(1970/Chevrolet) Tj"));
        assert!(text.contains("(Cocoa, FL) Tj"));
    }
}
