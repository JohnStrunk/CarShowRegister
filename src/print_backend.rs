//! Native cross-platform print dialog and report rendering backends.

use crate::cards::WindshieldCardDeck;
use crate::reports::PaginatedReport;

/// Outcome of invoking the operating system's native print dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintOutcome {
    /// The organizer confirmed printing and the job was submitted.
    Printed,
    /// The organizer canceled the native print dialog.
    Cancelled,
}

/// Launches the platform native print dialog and prints `report` if confirmed.
pub fn print_report_native(report: &PaginatedReport) -> Result<PrintOutcome, String> {
    if report.pages.is_empty() {
        return Err("Cannot print an empty report.".to_string());
    }
    platform_print_report(report)
}

/// Launches the platform native print dialog and prints `deck` if confirmed.
pub fn print_cards_native(deck: &WindshieldCardDeck) -> Result<PrintOutcome, String> {
    if deck.cards.is_empty() {
        return Err("There are no matching cards to print.".to_string());
    }
    platform_print_cards(deck)
}

#[cfg(target_os = "windows")]
fn platform_print_report(report: &PaginatedReport) -> Result<PrintOutcome, String> {
    win32::print_report_win32(report)
}

#[cfg(target_os = "windows")]
fn platform_print_cards(deck: &WindshieldCardDeck) -> Result<PrintOutcome, String> {
    win32::print_cards_win32(deck)
}

#[cfg(target_os = "linux")]
fn platform_print_report(report: &PaginatedReport) -> Result<PrintOutcome, String> {
    linux::print_report_linux(report)
}

#[cfg(target_os = "linux")]
fn platform_print_cards(deck: &WindshieldCardDeck) -> Result<PrintOutcome, String> {
    linux::print_cards_linux(deck)
}

#[cfg(target_os = "macos")]
fn platform_print_report(report: &PaginatedReport) -> Result<PrintOutcome, String> {
    macos::print_report_macos(report)
}

#[cfg(target_os = "macos")]
fn platform_print_cards(deck: &WindshieldCardDeck) -> Result<PrintOutcome, String> {
    macos::print_cards_macos(deck)
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn platform_print_report(_report: &PaginatedReport) -> Result<PrintOutcome, String> {
    Err("Native printing is not supported on this operating system.".to_string())
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn platform_print_cards(_deck: &WindshieldCardDeck) -> Result<PrintOutcome, String> {
    Err("Native printing is not supported on this operating system.".to_string())
}

// ============================================================================
// Windows backend (Win32 PrintDlgW + GDI vector rendering)
// ============================================================================

#[cfg(target_os = "windows")]
mod win32 {
    use std::ffi::c_void;
    use std::ptr;

    use crate::cards::{
        REGISTRATION_BOX_HEADING, WindshieldCard, WindshieldCardDeck, fit_serif_font_size_pt,
        layout as card_layout,
    };
    use crate::print_backend::PrintOutcome;
    use crate::reports::{
        BODY_FONT_SIZE_PT, BODY_LINE_HEIGHT_PT, BODY_PADDING_Y_PT, CELL_PADDING_X_PT,
        FILTER_FONT_SIZE_PT, FILTER_LINE_HEIGHT_PT, FOOTER_AREA_HEIGHT_PT, FOOTER_FONT_SIZE_PT,
        HEADER_FONT_SIZE_PT, HEADER_LINE_HEIGHT_PT, HEADER_PADDING_Y_PT, HEADER_TOTALS_FILL_RGB,
        PageSpec, PaginatedReport, ReportPage, TITLE_BLOCK_HEIGHT_PT, TITLE_FONT_SIZE_PT,
        TextAlign, row_fill_rgb,
    };

    type Handle = *mut c_void;
    type Hdc = *mut c_void;
    type Hwnd = *mut c_void;
    type Hglobal = *mut c_void;
    type Hgdiobj = *mut c_void;
    type Bool = i32;
    type Dword = u32;
    type Word = u16;
    type Short = i16;
    type Int = i32;
    type ColorRef = u32;

    const GMEM_MOVEABLE: u32 = 0x0002;
    const GMEM_ZEROINIT: u32 = 0x0040;
    const GHND: u32 = GMEM_MOVEABLE | GMEM_ZEROINIT;

    const PD_RETURNDC: Dword = 0x0000_0100;
    const PD_NOSELECTION: Dword = 0x0000_0004;
    const PD_NOPAGENUMS: Dword = 0x0000_0008;

    const DM_ORIENTATION: Dword = 0x0000_0001;
    const DM_PAPERSIZE: Dword = 0x0000_0002;
    const DMORIENT_PORTRAIT: Short = 1;
    const DMORIENT_LANDSCAPE: Short = 2;
    const DMPAPER_LETTER: Short = 1;

    const LOGPIXELSX: Int = 88;
    const LOGPIXELSY: Int = 90;
    const PHYSICALOFFSETX: Int = 112;
    const PHYSICALOFFSETY: Int = 113;

    const TRANSPARENT: Int = 1;
    const FW_NORMAL: Int = 400;
    const FW_BOLD: Int = 700;
    const DEFAULT_CHARSET: Dword = 1;
    const OUT_DEFAULT_PRECIS: Dword = 0;
    const CLIP_DEFAULT_PRECIS: Dword = 0;
    const CLEARTYPE_QUALITY: Dword = 5;
    const DEFAULT_PITCH: Dword = 0;
    const PS_SOLID: Int = 0;

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct Size {
        cx: i32,
        cy: i32,
    }

    #[repr(C)]
    struct DocInfoW {
        cb_size: Int,
        lpsz_doc_name: *const u16,
        lpsz_output: *const u16,
        lpsz_datatype: *const u16,
        fw_type: Dword,
    }

    #[repr(C)]
    struct DevModeW {
        dm_device_name: [u16; 32],
        dm_spec_version: Word,
        dm_driver_version: Word,
        dm_size: Word,
        dm_driver_extra: Word,
        dm_fields: Dword,
        dm_orientation: Short,
        dm_paper_size: Short,
        dm_paper_length: Short,
        dm_paper_width: Short,
        dm_scale: Short,
        dm_copies: Short,
        dm_default_source: Short,
        dm_print_quality: Short,
        dm_color: Short,
        dm_duplex: Short,
        dm_y_resolution: Short,
        dm_tt_option: Short,
        dm_collate: Short,
        dm_form_name: [u16; 32],
        dm_log_pixels: Word,
        dm_bits_per_pel: Dword,
        dm_pels_width: Dword,
        dm_pels_height: Dword,
        dm_display_flags: Dword,
        dm_display_frequency: Dword,
        dm_icm_method: Dword,
        dm_icm_intent: Dword,
        dm_media_type: Dword,
        dm_dither_type: Dword,
        dm_reserved1: Dword,
        dm_reserved2: Dword,
        dm_panning_width: Dword,
        dm_panning_height: Dword,
    }

    #[repr(C)]
    struct PrintDlgW {
        l_struct_size: Dword,
        hwnd_owner: Hwnd,
        h_dev_mode: Hglobal,
        h_dev_names: Hglobal,
        h_dc: Hdc,
        flags: Dword,
        n_from_page: Word,
        n_to_page: Word,
        n_min_page: Word,
        n_max_page: Word,
        n_copies: Word,
        h_instance: Handle,
        l_cust_data: isize,
        lpfn_print_hook: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> usize>,
        lpfn_setup_hook: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> usize>,
        lp_print_template_name: *const u16,
        lp_setup_template_name: *const u16,
        h_print_template: Hglobal,
        h_setup_template: Hglobal,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> Hglobal;
        fn GlobalLock(h_mem: Hglobal) -> *mut c_void;
        fn GlobalUnlock(h_mem: Hglobal) -> Bool;
        fn GlobalFree(h_mem: Hglobal) -> Hglobal;
    }

    #[link(name = "comdlg32")]
    unsafe extern "system" {
        fn PrintDlgW(lppd: *mut PrintDlgW) -> Bool;
        fn CommDlgExtendedError() -> Dword;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn DeleteDC(hdc: Hdc) -> Bool;
        fn DeleteObject(ho: Hgdiobj) -> Bool;
        fn SelectObject(hdc: Hdc, h: Hgdiobj) -> Hgdiobj;
        fn GetDeviceCaps(hdc: Hdc, index: Int) -> Int;
        fn StartDocW(hdc: Hdc, lpdi: *const DocInfoW) -> Int;
        fn EndDoc(hdc: Hdc) -> Int;
        fn AbortDoc(hdc: Hdc) -> Int;
        fn StartPage(hdc: Hdc) -> Int;
        fn EndPage(hdc: Hdc) -> Int;
        fn CreateFontW(
            c_height: Int,
            c_width: Int,
            c_escapement: Int,
            c_orientation: Int,
            c_weight: Int,
            b_italic: Dword,
            b_underline: Dword,
            b_strike_out: Dword,
            i_char_set: Dword,
            i_out_precision: Dword,
            i_clip_precision: Dword,
            i_quality: Dword,
            i_pitch_and_family: Dword,
            psz_face_name: *const u16,
        ) -> Hgdiobj;
        fn CreatePen(i_style: Int, c_width: Int, color: ColorRef) -> Hgdiobj;
        fn CreateSolidBrush(color: ColorRef) -> Hgdiobj;
        fn FillRect(hdc: Hdc, lprc: *const Rect, hbr: Hgdiobj) -> Int;
        fn SetBkMode(hdc: Hdc, mode: Int) -> Int;
        fn SetTextColor(hdc: Hdc, color: ColorRef) -> ColorRef;
        fn GetTextExtentPoint32W(hdc: Hdc, lp_string: *const u16, c: Int, psizl: *mut Size)
        -> Bool;
        fn TextOutW(hdc: Hdc, x: Int, y: Int, lp_string: *const u16, c: Int) -> Bool;
        fn MoveToEx(hdc: Hdc, x: Int, y: Int, lppt: *mut Point) -> Bool;
        fn LineTo(hdc: Hdc, x: Int, y: Int) -> Bool;
    }

    const fn rgb(r: u8, g: u8, b: u8) -> ColorRef {
        (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    struct GlobalGuard(Hglobal);
    impl Drop for GlobalGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: `self.0` is an owned Win32 global memory handle freed exactly once.
                unsafe {
                    GlobalFree(self.0);
                }
            }
        }
    }

    struct DcGuard(Hdc);
    impl Drop for DcGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: `self.0` is an owned printer DC created by `PrintDlgW`.
                unsafe {
                    DeleteDC(self.0);
                }
            }
        }
    }

    struct GdiObjGuard(Hgdiobj);
    impl Drop for GdiObjGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: `self.0` is an owned GDI object no longer selected into a DC.
                unsafe {
                    DeleteObject(self.0);
                }
            }
        }
    }

    fn create_letter_devmode(orientation: Short) -> Hglobal {
        let size = std::mem::size_of::<DevModeW>();
        // SAFETY: Allocates zero-initialized moveable global memory for `DEVMODEW`.
        let hmem = unsafe { GlobalAlloc(GHND, size) };
        if hmem.is_null() {
            return ptr::null_mut();
        }
        // SAFETY: `hmem` is valid and non-null.
        let ptr_raw = unsafe { GlobalLock(hmem) } as *mut DevModeW;
        if !ptr_raw.is_null() {
            // SAFETY: `ptr_raw` points to a valid zero-initialized `DevModeW`.
            unsafe {
                (*ptr_raw).dm_size = size as u16;
                (*ptr_raw).dm_fields = DM_ORIENTATION | DM_PAPERSIZE;
                (*ptr_raw).dm_orientation = orientation;
                (*ptr_raw).dm_paper_size = DMPAPER_LETTER;
                GlobalUnlock(hmem);
            }
        }
        hmem
    }

    fn create_letter_portrait_devmode() -> Hglobal {
        create_letter_devmode(DMORIENT_PORTRAIT)
    }

    fn create_letter_landscape_devmode() -> Hglobal {
        create_letter_devmode(DMORIENT_LANDSCAPE)
    }

    fn pt_to_px_x(pt: f32, dpi_x: f32, phys_offset_x: f32) -> i32 {
        (pt * dpi_x / 72.0 - phys_offset_x).round() as i32
    }

    fn pt_to_px_y(pt: f32, dpi_y: f32, phys_offset_y: f32) -> i32 {
        (pt * dpi_y / 72.0 - phys_offset_y).round() as i32
    }

    fn scale_px(pt: f32, dpi: f32) -> i32 {
        (pt * dpi / 72.0).round() as i32
    }

    fn make_font(pt: f32, dpi_y: f32, bold: bool) -> Result<GdiObjGuard, String> {
        let height = -((pt * dpi_y / 72.0).round().max(1.0) as i32);
        let weight = if bold { FW_BOLD } else { FW_NORMAL };
        let face = to_wide("Segoe UI");
        // SAFETY: `face` is a valid null-terminated UTF-16 string.
        let hfont = unsafe {
            CreateFontW(
                height,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                DEFAULT_PITCH,
                face.as_ptr(),
            )
        };
        if hfont.is_null() {
            return Err("Failed to create printer font.".to_string());
        }
        Ok(GdiObjGuard(hfont))
    }

    fn make_serif_font(
        pt: f32,
        dpi_y: f32,
        bold: bool,
        escapement_tenths_deg: i32,
    ) -> Result<GdiObjGuard, String> {
        let height = -((pt * dpi_y / 72.0).round().max(1.0) as i32);
        let weight = if bold { FW_BOLD } else { FW_NORMAL };
        let face = to_wide("Times New Roman");
        // SAFETY: `face` is a valid null-terminated UTF-16 string.
        let hfont = unsafe {
            CreateFontW(
                height,
                0,
                escapement_tenths_deg,
                escapement_tenths_deg,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                DEFAULT_PITCH,
                face.as_ptr(),
            )
        };
        if hfont.is_null() {
            return Err("Failed to create printer serif font.".to_string());
        }
        Ok(GdiObjGuard(hfont))
    }

    fn draw_centered_text_baseline(hdc: Hdc, center_x_px: i32, baseline_y_px: i32, text: &str) {
        if text.is_empty() {
            return;
        }
        let w = measure_text_px(hdc, text);
        // Estimate baseline-to-top using text extent height * 0.80.
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut sz = Size { cx: 0, cy: 0 };
        // SAFETY: `hdc` is valid and `wide`/`sz` are valid pointers.
        unsafe {
            GetTextExtentPoint32W(hdc, wide.as_ptr(), wide.len() as i32, &mut sz);
        }
        let top_y_px = baseline_y_px - ((sz.cy as f32) * 0.80).round() as i32;
        let x_px = center_x_px - w / 2;
        // SAFETY: `hdc` is valid and `wide` is live for the call.
        unsafe {
            TextOutW(hdc, x_px, top_y_px, wide.as_ptr(), wide.len() as i32);
        }
    }

    fn draw_text_baseline(hdc: Hdc, x_px: i32, baseline_y_px: i32, text: &str) {
        if text.is_empty() {
            return;
        }
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut sz = Size { cx: 0, cy: 0 };
        // SAFETY: `hdc` is valid and `wide`/`sz` are valid pointers.
        unsafe {
            GetTextExtentPoint32W(hdc, wide.as_ptr(), wide.len() as i32, &mut sz);
        }
        let top_y_px = baseline_y_px - ((sz.cy as f32) * 0.80).round() as i32;
        // SAFETY: `hdc` is valid and `wide` is live for the call.
        unsafe {
            TextOutW(hdc, x_px, top_y_px, wide.as_ptr(), wide.len() as i32);
        }
    }

    fn draw_rect_outline(
        hdc: Hdc,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        width_px: i32,
        color: ColorRef,
    ) {
        // SAFETY: Creating, selecting, drawing with, and deleting a temporary pen on `hdc`.
        unsafe {
            let pen = CreatePen(PS_SOLID, width_px.max(1), color);
            if pen.is_null() {
                return;
            }
            let old_pen = SelectObject(hdc, pen);
            let mut prev = Point { x: 0, y: 0 };
            MoveToEx(hdc, left, top, &mut prev);
            LineTo(hdc, right, top);
            LineTo(hdc, right, bottom);
            LineTo(hdc, left, bottom);
            LineTo(hdc, left, top);
            SelectObject(hdc, old_pen);
            DeleteObject(pen);
        }
    }

    fn draw_aligned_text(
        hdc: Hdc,
        x_left_px: i32,
        col_width_px: i32,
        pad_x_px: i32,
        y_px: i32,
        text: &str,
        align: TextAlign,
    ) {
        if text.is_empty() {
            return;
        }
        let wide: Vec<u16> = text.encode_utf16().collect();
        let len = wide.len() as i32;
        let mut sz = Size { cx: 0, cy: 0 };
        // SAFETY: `wide` has length `len` and `sz` is a valid output struct.
        unsafe {
            GetTextExtentPoint32W(hdc, wide.as_ptr(), len, &mut sz);
        }
        let inner_w = (col_width_px - 2 * pad_x_px).max(0);
        let x = match align {
            TextAlign::Left => x_left_px + pad_x_px,
            TextAlign::Center => x_left_px + pad_x_px + ((inner_w - sz.cx) / 2).max(0),
            TextAlign::Right => x_left_px + col_width_px - pad_x_px - sz.cx.min(inner_w),
        };
        // SAFETY: `hdc` is a valid printer DC and `wide` has length `len`.
        unsafe {
            TextOutW(hdc, x, y_px, wide.as_ptr(), len);
        }
    }

    fn draw_raw_text(hdc: Hdc, x_px: i32, y_px: i32, text: &str) {
        if text.is_empty() {
            return;
        }
        let wide: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: `hdc` is a valid printer DC and `wide` is live for the call.
        unsafe {
            TextOutW(hdc, x_px, y_px, wide.as_ptr(), wide.len() as i32);
        }
    }

    fn measure_text_px(hdc: Hdc, text: &str) -> i32 {
        if text.is_empty() {
            return 0;
        }
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut sz = Size { cx: 0, cy: 0 };
        // SAFETY: `hdc` is valid and `wide`/`sz` are valid pointers.
        unsafe {
            GetTextExtentPoint32W(hdc, wide.as_ptr(), wide.len() as i32, &mut sz);
        }
        sz.cx
    }

    fn draw_hline(hdc: Hdc, x1: i32, x2: i32, y: i32, width_px: i32, color: ColorRef) {
        // SAFETY: Creating, selecting, drawing with, and deleting a temporary pen on `hdc`.
        unsafe {
            let pen = CreatePen(PS_SOLID, width_px.max(1), color);
            if pen.is_null() {
                return;
            }
            let old_pen = SelectObject(hdc, pen);
            let mut prev = Point { x: 0, y: 0 };
            MoveToEx(hdc, x1, y, &mut prev);
            LineTo(hdc, x2, y);
            SelectObject(hdc, old_pen);
            DeleteObject(pen);
        }
    }

    fn fill_rect_color(hdc: Hdc, left: i32, top: i32, right: i32, bottom: i32, color: ColorRef) {
        let rc = Rect {
            left,
            top,
            right,
            bottom,
        };
        // SAFETY: `rc` is a valid rectangle and `brush` is freed before return.
        unsafe {
            let brush = CreateSolidBrush(color);
            if brush.is_null() {
                return;
            }
            FillRect(hdc, &rc, brush);
            DeleteObject(brush);
        }
    }

    struct Fonts {
        title: GdiObjGuard,
        filter: GdiObjGuard,
        header: GdiObjGuard,
        body: GdiObjGuard,
        body_bold: GdiObjGuard,
        footer: GdiObjGuard,
    }

    #[derive(Clone, Copy)]
    struct DeviceMetrics {
        dpi_x: f32,
        dpi_y: f32,
        phys_offset_x: f32,
        phys_offset_y: f32,
    }

    fn render_page(
        hdc: Hdc,
        page: &ReportPage,
        report: &PaginatedReport,
        fonts: &Fonts,
        metrics: DeviceMetrics,
    ) {
        let DeviceMetrics {
            dpi_x,
            dpi_y,
            phys_offset_x,
            phys_offset_y,
        } = metrics;
        let spec = report.page_spec;
        let left_pt = spec.margin_pt;
        let right_pt = spec.width_pt - spec.margin_pt;
        let top_pt = spec.margin_pt;
        let table_w_pt: f32 = page.columns.iter().map(|c| c.width_pt).sum();

        let left_px = pt_to_px_x(left_pt, dpi_x, phys_offset_x);
        let right_px = pt_to_px_x(right_pt, dpi_x, phys_offset_x);
        let table_right_px = pt_to_px_x(left_pt + table_w_pt, dpi_x, phys_offset_x);
        let pad_x_px = scale_px(CELL_PADDING_X_PT, dpi_x);
        let rule_thin = (dpi_y / 144.0).round().max(1.0) as i32;
        let rule_med = (dpi_y / 72.0).round().max(1.0) as i32;

        // SAFETY: `hdc` is an active printer DC inside StartPage/EndPage.
        unsafe {
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, rgb(0, 0, 0));
        }

        // Title
        // SAFETY: Selecting valid font into `hdc` and restoring original afterward.
        let prev_font = unsafe { SelectObject(hdc, fonts.title.0) };
        draw_raw_text(
            hdc,
            left_px,
            pt_to_px_y(top_pt, dpi_y, phys_offset_y),
            &page.title,
        );

        // Optional active filter summary block between title and table column headers
        if !page.filter_lines.is_empty() {
            // SAFETY: `fonts.filter` is a valid GDI font.
            unsafe {
                SelectObject(hdc, fonts.filter.0);
                SetTextColor(hdc, rgb(64, 64, 64));
            }
            let filter_top_pt = top_pt + TITLE_BLOCK_HEIGHT_PT;
            for (line_idx, line) in page.filter_lines.iter().enumerate() {
                let line_y_pt = filter_top_pt + (line_idx as f32) * FILTER_LINE_HEIGHT_PT;
                draw_raw_text(
                    hdc,
                    left_px,
                    pt_to_px_y(line_y_pt, dpi_y, phys_offset_y),
                    line,
                );
            }
            // SAFETY: Restore black text color for table headers and body.
            unsafe {
                SetTextColor(hdc, rgb(0, 0, 0));
            }
        }

        // Header band
        let header_top_pt = top_pt + TITLE_BLOCK_HEIGHT_PT + page.filter_block_height_pt;
        let header_bottom_pt = header_top_pt + page.header_height_pt;
        let header_top_px = pt_to_px_y(header_top_pt, dpi_y, phys_offset_y);
        let header_bottom_px = pt_to_px_y(header_bottom_pt, dpi_y, phys_offset_y);

        let (hr, hg, hb) = HEADER_TOTALS_FILL_RGB;
        fill_rect_color(
            hdc,
            left_px,
            header_top_px,
            table_right_px,
            header_bottom_px,
            rgb(hr, hg, hb),
        );
        draw_hline(
            hdc,
            left_px,
            table_right_px,
            header_top_px,
            rule_med,
            rgb(64, 64, 64),
        );
        draw_hline(
            hdc,
            left_px,
            table_right_px,
            header_bottom_px,
            rule_med,
            rgb(64, 64, 64),
        );

        // SAFETY: `fonts.header` is a valid GDI font.
        unsafe {
            SelectObject(hdc, fonts.header.0);
        }
        let mut col_x_pt = left_pt;
        for (col, lines) in page.columns.iter().zip(page.wrapped_headers.iter()) {
            let col_x_px = pt_to_px_x(col_x_pt, dpi_x, phys_offset_x);
            let col_w_px = scale_px(col.width_pt, dpi_x);
            for (line_idx, line) in lines.iter().enumerate() {
                let line_y_pt =
                    header_top_pt + HEADER_PADDING_Y_PT + (line_idx as f32) * HEADER_LINE_HEIGHT_PT;
                draw_aligned_text(
                    hdc,
                    col_x_px,
                    col_w_px,
                    pad_x_px,
                    pt_to_px_y(line_y_pt, dpi_y, phys_offset_y),
                    line,
                    col.align,
                );
            }
            col_x_pt += col.width_pt;
        }

        // Body and totals rows
        let mut cursor_y_pt = header_bottom_pt;
        for (row_idx, row) in page.rows.iter().enumerate() {
            let row_bottom_pt = cursor_y_pt + row.height_pt;
            let row_top_px = pt_to_px_y(cursor_y_pt, dpi_y, phys_offset_y);
            let row_bottom_px = pt_to_px_y(row_bottom_pt, dpi_y, phys_offset_y);

            if let Some((r, g, b)) = row_fill_rgb(row_idx, row.is_totals) {
                fill_rect_color(
                    hdc,
                    left_px,
                    row_top_px,
                    table_right_px,
                    row_bottom_px,
                    rgb(r, g, b),
                );
            }

            if row.is_totals {
                draw_hline(
                    hdc,
                    left_px,
                    table_right_px,
                    row_top_px,
                    rule_med,
                    rgb(38, 38, 38),
                );
                // SAFETY: `fonts.body_bold` is a valid GDI font.
                unsafe {
                    SelectObject(hdc, fonts.body_bold.0);
                }
            } else {
                // SAFETY: `fonts.body` is a valid GDI font.
                unsafe {
                    SelectObject(hdc, fonts.body.0);
                }
            }

            let mut x_pt = left_pt;
            for (col, lines) in page.columns.iter().zip(row.cells.iter()) {
                let col_x_px = pt_to_px_x(x_pt, dpi_x, phys_offset_x);
                let col_w_px = scale_px(col.width_pt, dpi_x);
                for (line_idx, line) in lines.iter().enumerate() {
                    let line_y_pt =
                        cursor_y_pt + BODY_PADDING_Y_PT + (line_idx as f32) * BODY_LINE_HEIGHT_PT;
                    draw_aligned_text(
                        hdc,
                        col_x_px,
                        col_w_px,
                        pad_x_px,
                        pt_to_px_y(line_y_pt, dpi_y, phys_offset_y),
                        line,
                        col.align,
                    );
                }
                x_pt += col.width_pt;
            }

            let (line_w, gray) = if row.is_totals {
                (rule_med, rgb(64, 64, 64))
            } else {
                (rule_thin, rgb(200, 200, 200))
            };
            draw_hline(hdc, left_px, table_right_px, row_bottom_px, line_w, gray);
            cursor_y_pt = row_bottom_pt;
        }

        // Footer
        let footer_rule_pt = spec.height_pt - spec.margin_pt - FOOTER_AREA_HEIGHT_PT + 4.0;
        let footer_text_pt = spec.height_pt - spec.margin_pt - FOOTER_FONT_SIZE_PT - 4.0;
        let footer_rule_px = pt_to_px_y(footer_rule_pt, dpi_y, phys_offset_y);
        let footer_text_px = pt_to_px_y(footer_text_pt, dpi_y, phys_offset_y);
        draw_hline(
            hdc,
            left_px,
            right_px,
            footer_rule_px,
            rule_thin,
            rgb(153, 153, 153),
        );

        // SAFETY: `fonts.footer` is a valid GDI font.
        unsafe {
            SelectObject(hdc, fonts.footer.0);
            SetTextColor(hdc, rgb(51, 51, 51));
        }
        draw_raw_text(hdc, left_px, footer_text_px, &page.footer_left);
        let center_w = measure_text_px(hdc, &page.footer_center);
        let center_x = left_px + (right_px - left_px - center_w) / 2;
        draw_raw_text(hdc, center_x, footer_text_px, &page.footer_center);
        let right_w = measure_text_px(hdc, &page.footer_right);
        draw_raw_text(hdc, right_px - right_w, footer_text_px, &page.footer_right);

        // SAFETY: Restore previous font before `Fonts` drops its owned GDI handles.
        unsafe {
            SelectObject(hdc, prev_font);
        }
    }

    pub fn print_report_win32(report: &PaginatedReport) -> Result<PrintOutcome, String> {
        let initial_devmode = create_letter_portrait_devmode();
        let mut pd = PrintDlgW {
            l_struct_size: std::mem::size_of::<PrintDlgW>() as Dword,
            hwnd_owner: ptr::null_mut(),
            h_dev_mode: initial_devmode,
            h_dev_names: ptr::null_mut(),
            h_dc: ptr::null_mut(),
            flags: PD_RETURNDC | PD_NOPAGENUMS | PD_NOSELECTION,
            n_from_page: 1,
            n_to_page: report.pages.len().min(u16::MAX as usize) as u16,
            n_min_page: 1,
            n_max_page: report.pages.len().min(u16::MAX as usize) as u16,
            n_copies: 1,
            h_instance: ptr::null_mut(),
            l_cust_data: 0,
            lpfn_print_hook: None,
            lpfn_setup_hook: None,
            lp_print_template_name: ptr::null(),
            lp_setup_template_name: ptr::null(),
            h_print_template: ptr::null_mut(),
            h_setup_template: ptr::null_mut(),
        };

        // SAFETY: `pd` has accurate `l_struct_size` and valid fields.
        let ok = unsafe { PrintDlgW(&mut pd) };
        let _dev_mode_guard = GlobalGuard(pd.h_dev_mode);
        let _dev_names_guard = GlobalGuard(pd.h_dev_names);

        if ok == 0 {
            // SAFETY: Safe query immediately after `PrintDlgW` returned 0.
            let err_code = unsafe { CommDlgExtendedError() };
            if err_code == 0 {
                return Ok(PrintOutcome::Cancelled);
            }
            return Err(format!(
                "Could not open the print dialog (error 0x{err_code:X})."
            ));
        }

        if pd.h_dc.is_null() {
            return Err("The print dialog did not return a printer device context.".to_string());
        }
        let hdc_guard = DcGuard(pd.h_dc);
        let hdc = hdc_guard.0;

        // SAFETY: `hdc` is a valid printer DC.
        let metrics = unsafe {
            DeviceMetrics {
                dpi_x: GetDeviceCaps(hdc, LOGPIXELSX).max(72) as f32,
                dpi_y: GetDeviceCaps(hdc, LOGPIXELSY).max(72) as f32,
                phys_offset_x: GetDeviceCaps(hdc, PHYSICALOFFSETX).max(0) as f32,
                phys_offset_y: GetDeviceCaps(hdc, PHYSICALOFFSETY).max(0) as f32,
            }
        };

        let fonts = Fonts {
            title: make_font(TITLE_FONT_SIZE_PT, metrics.dpi_y, true)?,
            filter: make_font(FILTER_FONT_SIZE_PT, metrics.dpi_y, false)?,
            header: make_font(HEADER_FONT_SIZE_PT, metrics.dpi_y, true)?,
            body: make_font(BODY_FONT_SIZE_PT, metrics.dpi_y, false)?,
            body_bold: make_font(BODY_FONT_SIZE_PT, metrics.dpi_y, true)?,
            footer: make_font(FOOTER_FONT_SIZE_PT, metrics.dpi_y, false)?,
        };

        let doc_name = to_wide(&report.title);
        let doc_info = DocInfoW {
            cb_size: std::mem::size_of::<DocInfoW>() as Int,
            lpsz_doc_name: doc_name.as_ptr(),
            lpsz_output: ptr::null(),
            lpsz_datatype: ptr::null(),
            fw_type: 0,
        };

        // SAFETY: `hdc` and `doc_info` (with live `doc_name`) are valid for `StartDocW`.
        if unsafe { StartDocW(hdc, &doc_info) } <= 0 {
            return Err("Failed to start the print job.".to_string());
        }

        for page in &report.pages {
            // SAFETY: Inside an active `StartDocW` session.
            if unsafe { StartPage(hdc) } <= 0 {
                unsafe {
                    AbortDoc(hdc);
                }
                return Err(format!("Failed to start page {}.", page.page_number));
            }

            render_page(hdc, page, report, &fonts, metrics);

            // SAFETY: Matches the preceding `StartPage` call.
            if unsafe { EndPage(hdc) } <= 0 {
                unsafe {
                    AbortDoc(hdc);
                }
                return Err(format!("Failed to finish page {}.", page.page_number));
            }
        }

        // SAFETY: Matches the preceding `StartDocW` call.
        if unsafe { EndDoc(hdc) } <= 0 {
            return Err("Failed to finish the print job.".to_string());
        }

        Ok(PrintOutcome::Printed)
    }

    fn render_card_page(
        hdc: Hdc,
        card: &WindshieldCard,
        _spec: PageSpec,
        metrics: DeviceMetrics,
    ) -> Result<(), String> {
        let DeviceMetrics {
            dpi_x,
            dpi_y,
            phys_offset_x,
            phys_offset_y,
        } = metrics;

        let border_px = (card_layout::BOX_BORDER_PT * dpi_y / 72.0).round().max(1.0) as i32;
        let line_px = (card_layout::FIELD_LINE_WIDTH_PT * dpi_y / 72.0)
            .round()
            .max(1.0) as i32;

        // SAFETY: `hdc` is an active printer DC inside StartPage/EndPage.
        unsafe {
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, rgb(0, 0, 0));
        }

        // 1. Optional show title (top-left, bold serif)
        if let Some(ref show_name) = card.show_name {
            let size = fit_serif_font_size_pt(
                show_name,
                card_layout::TITLE_FONT_SIZE_PT,
                card_layout::TITLE_MAX_WIDTH_PT,
                true,
            );
            let font = make_serif_font(size, dpi_y, true, 0)?;
            // SAFETY: Restores previous font before `font` is dropped.
            unsafe {
                let prev = SelectObject(hdc, font.0);
                draw_text_baseline(
                    hdc,
                    pt_to_px_x(card_layout::TITLE_X_PT, dpi_x, phys_offset_x),
                    pt_to_px_y(card_layout::TITLE_BASELINE_Y_PT, dpi_y, phys_offset_y),
                    show_name,
                );
                SelectObject(hdc, prev);
            }
        }

        // 2. Bordered registration number box
        let box_left_px = pt_to_px_x(card_layout::BOX_LEFT_PT, dpi_x, phys_offset_x);
        let box_right_px = pt_to_px_x(card_layout::BOX_RIGHT_PT, dpi_x, phys_offset_x);
        let box_top_px = pt_to_px_y(card_layout::BOX_TOP_PT, dpi_y, phys_offset_y);
        let box_bottom_px = pt_to_px_y(card_layout::BOX_BOTTOM_PT, dpi_y, phys_offset_y);
        let box_center_x_px = (box_left_px + box_right_px) / 2;

        draw_rect_outline(
            hdc,
            box_left_px,
            box_top_px,
            box_right_px,
            box_bottom_px,
            border_px,
            rgb(0, 0, 0),
        );

        let heading_font = make_serif_font(card_layout::BOX_HEADING_FONT_SIZE_PT, dpi_y, true, 0)?;
        // SAFETY: Restores previous font before `heading_font` is dropped.
        unsafe {
            let prev = SelectObject(hdc, heading_font.0);
            draw_centered_text_baseline(
                hdc,
                box_center_x_px,
                pt_to_px_y(card_layout::BOX_HEADING_BASELINE_Y_PT, dpi_y, phys_offset_y),
                REGISTRATION_BOX_HEADING,
            );
            SelectObject(hdc, prev);
        }

        // 3. Car number inside box
        if let Some(car_number) = card.car_number {
            let car_str = car_number.to_string();
            let car_size = fit_serif_font_size_pt(
                &car_str,
                card_layout::CAR_NUMBER_FONT_SIZE_PT,
                card_layout::CAR_NUMBER_MAX_WIDTH_PT,
                false,
            );
            let car_y_pt = if card.show_member_text() {
                card_layout::CAR_NUMBER_BASELINE_Y_MEMBER_PT
            } else {
                card_layout::CAR_NUMBER_BASELINE_Y_STD_PT
            };
            let car_font = make_serif_font(car_size, dpi_y, false, 0)?;
            // SAFETY: Restores previous font before `car_font` is dropped.
            unsafe {
                let prev = SelectObject(hdc, car_font.0);
                draw_centered_text_baseline(
                    hdc,
                    box_center_x_px,
                    pt_to_px_y(car_y_pt, dpi_y, phys_offset_y),
                    &car_str,
                );
                SelectObject(hdc, prev);
            }
        }

        // 4. Member markings (`Do Not Judge` inside box, `Member Vehicle` below box)
        if let Some(note) = card.registration_box_note() {
            let note_size = fit_serif_font_size_pt(
                note,
                card_layout::DO_NOT_JUDGE_FONT_SIZE_PT,
                card_layout::CAR_NUMBER_MAX_WIDTH_PT,
                true,
            );
            let note_font = make_serif_font(note_size, dpi_y, true, 0)?;
            // SAFETY: Restores previous font before `note_font` is dropped.
            unsafe {
                let prev = SelectObject(hdc, note_font.0);
                draw_centered_text_baseline(
                    hdc,
                    box_center_x_px,
                    pt_to_px_y(
                        card_layout::DO_NOT_JUDGE_BASELINE_Y_PT,
                        dpi_y,
                        phys_offset_y,
                    ),
                    note,
                );
                SelectObject(hdc, prev);
            }
        }

        if let Some(banner) = card.member_banner() {
            let banner_font =
                make_serif_font(card_layout::MEMBER_BANNER_FONT_SIZE_PT, dpi_y, true, 0)?;
            // SAFETY: Restores previous font before `banner_font` is dropped.
            unsafe {
                let prev = SelectObject(hdc, banner_font.0);
                draw_centered_text_baseline(
                    hdc,
                    pt_to_px_x(card_layout::MEMBER_BANNER_CENTER_X_PT, dpi_x, phys_offset_x),
                    pt_to_px_y(
                        card_layout::MEMBER_BANNER_BASELINE_Y_PT,
                        dpi_y,
                        phys_offset_y,
                    ),
                    banner,
                );
                SelectObject(hdc, prev);
            }
        }

        // 5. Rotated owner name starting at the lower-left 0.5" margin (90° CCW, bottom-to-top)
        if let Some(ref owner) = card.person_name {
            let owner_size = fit_serif_font_size_pt(
                owner,
                card_layout::OWNER_NAME_FONT_SIZE_PT,
                card_layout::OWNER_NAME_MAX_SPAN_PT,
                false,
            );
            let owner_font = make_serif_font(owner_size, dpi_y, false, 900)?;
            let wide: Vec<u16> = owner.encode_utf16().collect();
            let x_px = pt_to_px_x(card_layout::OWNER_NAME_LEFT_X_PT, dpi_x, phys_offset_x);
            let start_y_px = pt_to_px_y(card_layout::OWNER_NAME_BOTTOM_Y_PT, dpi_y, phys_offset_y);
            // SAFETY: Restores previous font before `owner_font` is dropped.
            unsafe {
                let prev = SelectObject(hdc, owner_font.0);
                TextOutW(hdc, x_px, start_y_px, wide.as_ptr(), wide.len() as i32);
                SelectObject(hdc, prev);
            }
        }

        // 6. Bottom labeled underlined fields
        let label_font = make_serif_font(card_layout::FIELD_LABEL_FONT_SIZE_PT, dpi_y, true, 0)?;
        let label_x_px = pt_to_px_x(card_layout::FIELD_LABEL_X_PT, dpi_x, phys_offset_x);
        let line_end_x_px = pt_to_px_x(card_layout::FIELD_LINE_END_X_PT, dpi_x, phys_offset_x);
        let fields = [
            (
                "YEAR/MAKE:",
                card_layout::YEAR_MAKE_Y_PT,
                card_layout::YEAR_MAKE_LINE_START_X_PT,
                card.year_make.as_deref(),
            ),
            (
                "MODEL:",
                card_layout::MODEL_Y_PT,
                card_layout::MODEL_LINE_START_X_PT,
                card.model.as_deref(),
            ),
            (
                "CITY:",
                card_layout::CITY_Y_PT,
                card_layout::CITY_LINE_START_X_PT,
                card.city_state.as_deref(),
            ),
        ];

        for (label, y_top_pt, line_start_x_pt, value_opt) in fields {
            let y_px = pt_to_px_y(y_top_pt, dpi_y, phys_offset_y);
            let line_start_x_px = pt_to_px_x(line_start_x_pt, dpi_x, phys_offset_x);
            // SAFETY: Restores previous font before next iteration or drop.
            unsafe {
                let prev = SelectObject(hdc, label_font.0);
                draw_text_baseline(hdc, label_x_px, y_px, label);
                SelectObject(hdc, prev);
            }
            draw_hline(
                hdc,
                line_start_x_px,
                line_end_x_px,
                y_px,
                line_px,
                rgb(0, 0, 0),
            );

            if let Some(value) = value_opt {
                let max_w_pt = card_layout::FIELD_LINE_END_X_PT - line_start_x_pt - 8.0;
                let val_size = fit_serif_font_size_pt(
                    value,
                    card_layout::FIELD_VALUE_FONT_SIZE_PT,
                    max_w_pt,
                    false,
                );
                let val_font = make_serif_font(val_size, dpi_y, false, 0)?;
                let val_baseline_px = pt_to_px_y(
                    y_top_pt - card_layout::FIELD_VALUE_GAP_PT,
                    dpi_y,
                    phys_offset_y,
                );
                // SAFETY: Restores previous font before `val_font` is dropped.
                unsafe {
                    let prev = SelectObject(hdc, val_font.0);
                    draw_text_baseline(
                        hdc,
                        pt_to_px_x(line_start_x_pt + 4.0, dpi_x, phys_offset_x),
                        val_baseline_px,
                        value,
                    );
                    SelectObject(hdc, prev);
                }
            }
        }

        Ok(())
    }

    pub fn print_cards_win32(deck: &WindshieldCardDeck) -> Result<PrintOutcome, String> {
        let initial_devmode = create_letter_landscape_devmode();
        let mut pd = PrintDlgW {
            l_struct_size: std::mem::size_of::<PrintDlgW>() as Dword,
            hwnd_owner: ptr::null_mut(),
            h_dev_mode: initial_devmode,
            h_dev_names: ptr::null_mut(),
            h_dc: ptr::null_mut(),
            flags: PD_RETURNDC | PD_NOPAGENUMS | PD_NOSELECTION,
            n_from_page: 1,
            n_to_page: deck.cards.len().min(u16::MAX as usize) as u16,
            n_min_page: 1,
            n_max_page: deck.cards.len().min(u16::MAX as usize) as u16,
            n_copies: 1,
            h_instance: ptr::null_mut(),
            l_cust_data: 0,
            lpfn_print_hook: None,
            lpfn_setup_hook: None,
            lp_print_template_name: ptr::null(),
            lp_setup_template_name: ptr::null(),
            h_print_template: ptr::null_mut(),
            h_setup_template: ptr::null_mut(),
        };

        // SAFETY: `pd` has accurate `l_struct_size` and valid fields.
        let ok = unsafe { PrintDlgW(&mut pd) };
        let _dev_mode_guard = GlobalGuard(pd.h_dev_mode);
        let _dev_names_guard = GlobalGuard(pd.h_dev_names);

        if ok == 0 {
            // SAFETY: Safe query immediately after `PrintDlgW` returned 0.
            let err_code = unsafe { CommDlgExtendedError() };
            if err_code == 0 {
                return Ok(PrintOutcome::Cancelled);
            }
            return Err(format!(
                "Could not open the print dialog (error 0x{err_code:X})."
            ));
        }

        if pd.h_dc.is_null() {
            return Err("The print dialog did not return a printer device context.".to_string());
        }
        let hdc_guard = DcGuard(pd.h_dc);
        let hdc = hdc_guard.0;

        // SAFETY: `hdc` is a valid printer DC.
        let metrics = unsafe {
            DeviceMetrics {
                dpi_x: GetDeviceCaps(hdc, LOGPIXELSX).max(72) as f32,
                dpi_y: GetDeviceCaps(hdc, LOGPIXELSY).max(72) as f32,
                phys_offset_x: GetDeviceCaps(hdc, PHYSICALOFFSETX).max(0) as f32,
                phys_offset_y: GetDeviceCaps(hdc, PHYSICALOFFSETY).max(0) as f32,
            }
        };

        let doc_name = to_wide(&deck.title);
        let doc_info = DocInfoW {
            cb_size: std::mem::size_of::<DocInfoW>() as Int,
            lpsz_doc_name: doc_name.as_ptr(),
            lpsz_output: ptr::null(),
            lpsz_datatype: ptr::null(),
            fw_type: 0,
        };

        // SAFETY: `hdc` and `doc_info` (with live `doc_name`) are valid for `StartDocW`.
        if unsafe { StartDocW(hdc, &doc_info) } <= 0 {
            return Err("Failed to start the print job.".to_string());
        }

        for (idx, card) in deck.cards.iter().enumerate() {
            // SAFETY: Inside an active `StartDocW` session.
            if unsafe { StartPage(hdc) } <= 0 {
                unsafe {
                    AbortDoc(hdc);
                }
                return Err(format!("Failed to start card page {}.", idx + 1));
            }

            if let Err(err) = render_card_page(hdc, card, deck.page_spec, metrics) {
                unsafe {
                    AbortDoc(hdc);
                }
                return Err(err);
            }

            // SAFETY: Matches the preceding `StartPage` call.
            if unsafe { EndPage(hdc) } <= 0 {
                unsafe {
                    AbortDoc(hdc);
                }
                return Err(format!("Failed to finish card page {}.", idx + 1));
            }
        }

        // SAFETY: Matches the preceding `StartDocW` call.
        if unsafe { EndDoc(hdc) } <= 0 {
            return Err("Failed to finish the print job.".to_string());
        }

        Ok(PrintOutcome::Printed)
    }
}

// ============================================================================
// Linux backend (XDG Desktop Portal `org.freedesktop.portal.Print` via zbus)
// ============================================================================

#[cfg(target_os = "linux")]
mod linux {
    use std::collections::HashMap;
    use std::fs::{File, OpenOptions};
    use std::future::poll_fn;
    use std::io::{Seek, SeekFrom, Write};
    use std::os::fd::AsFd;
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};
    use std::pin::Pin;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    use futures_core::Stream;
    use zbus::proxy::{Builder as ProxyBuilder, CacheProperties, SignalStream};
    use zbus::{Connection, Fd, OwnedObjectPath, OwnedVariant, Proxy, Variant};

    use crate::cards::{WindshieldCardDeck, render_cards_pdf};
    use crate::print_backend::PrintOutcome;
    use crate::reports::{PaginatedReport, render_report_pdf};

    const PORTAL_BUS_NAME: &str = "org.freedesktop.portal.Desktop";
    const PORTAL_OBJECT_PATH: &str = "/org/freedesktop/portal/desktop";
    const PORTAL_PRINT_INTERFACE: &str = "org.freedesktop.portal.Print";
    const PORTAL_REQUEST_INTERFACE: &str = "org.freedesktop.portal.Request";
    const PORTAL_REQUEST_PATH_PREFIX: &str = "/org/freedesktop/portal/desktop/request";

    static TOKEN_COUNTER: AtomicU64 = AtomicU64::new(0);

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum PortalResponse {
        Succeeded,
        Cancelled,
    }

    struct TempPdfFile {
        path: PathBuf,
        file: File,
    }

    impl Drop for TempPdfFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }

    fn unique_token(prefix: &str) -> String {
        let seq = TOKEN_COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        format!("{prefix}_{}_{nanos}_{seq}", std::process::id())
    }

    fn predicted_request_path(unique_name: &str, handle_token: &str) -> String {
        let sender = unique_name.trim_start_matches(':').replace('.', "_");
        format!("{PORTAL_REQUEST_PATH_PREFIX}/{sender}/{handle_token}")
    }

    fn write_temp_pdf_in(dir: &Path, pdf_bytes: &[u8]) -> Result<TempPdfFile, String> {
        let path = dir.join(format!("{}.pdf", unique_token("car_show_report")));
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .map_err(|e| format!("Failed to create temporary report: {e}"))?;
        let mut temp = TempPdfFile { path, file };
        temp.file
            .write_all(pdf_bytes)
            .map_err(|e| format!("Failed to write temporary report: {e}"))?;
        temp.file
            .flush()
            .map_err(|e| format!("Failed to flush temporary report: {e}"))?;
        temp.file
            .seek(SeekFrom::Start(0))
            .map_err(|e| format!("Failed to rewind temporary report: {e}"))?;
        Ok(temp)
    }

    async fn next_stream_item<S: Stream + Unpin>(stream: &mut S) -> Option<S::Item> {
        poll_fn(|cx| Pin::new(&mut *stream).poll_next(cx)).await
    }

    fn extract_print_token(results: &HashMap<String, OwnedVariant>) -> Result<u32, String> {
        let value = results
            .get("token")
            .ok_or_else(|| "Print portal did not return a print token.".to_string())?;
        u32::try_from(value)
            .map_err(|e| format!("Print portal returned an invalid print token: {e}"))
    }

    fn interpret_portal_response(code: u32, operation: &str) -> Result<PortalResponse, String> {
        match code {
            0 => Ok(PortalResponse::Succeeded),
            1 => Ok(PortalResponse::Cancelled),
            other => Err(format!("{operation} failed (code {other}).")),
        }
    }

    fn default_print_settings<'a>(landscape: bool) -> HashMap<&'a str, Variant<'a>> {
        let mut settings = HashMap::new();
        settings.insert(
            "orientation",
            Variant::from(if landscape { "landscape" } else { "portrait" }),
        );
        settings
    }

    fn default_letter_page_setup<'a>() -> HashMap<&'a str, Variant<'a>> {
        let mut page_setup = HashMap::new();
        page_setup.insert("PPDName", Variant::from("Letter"));
        page_setup.insert("Width", Variant::from(215.9_f64));
        page_setup.insert("Height", Variant::from(279.4_f64));
        page_setup.insert("MarginTop", Variant::from(12.7_f64));
        page_setup.insert("MarginBottom", Variant::from(12.7_f64));
        page_setup.insert("MarginLeft", Variant::from(12.7_f64));
        page_setup.insert("MarginRight", Variant::from(12.7_f64));
        page_setup
    }

    async fn subscribe_portal_response(
        conn: &Connection,
        request_path: &str,
    ) -> Result<SignalStream<'static>, String> {
        let proxy: Proxy<'_> = ProxyBuilder::new(conn)
            .destination(PORTAL_BUS_NAME)
            .path(request_path)
            .interface(PORTAL_REQUEST_INTERFACE)
            .cache_properties(CacheProperties::No)
            .build()
            .await
            .map_err(|e| format!("Failed to subscribe to print portal response: {e}"))?;

        proxy
            .receive_signal("Response")
            .await
            .map_err(|e| format!("Failed to listen for print portal response: {e}"))
    }

    async fn await_portal_response(
        conn: &Connection,
        pre_subscribed: Option<(String, SignalStream<'static>)>,
        returned_path: &OwnedObjectPath,
    ) -> Result<(u32, HashMap<String, OwnedVariant>), String> {
        let mut stream = match pre_subscribed {
            Some((expected_path, stream)) if returned_path.as_str() == expected_path => stream,
            _ => subscribe_portal_response(conn, returned_path.as_str()).await?,
        };
        let msg = next_stream_item(&mut stream)
            .await
            .ok_or_else(|| "Print portal closed before responding.".to_string())?;
        msg.body()
            .deserialize::<(u32, HashMap<String, OwnedVariant>)>()
            .map_err(|e| format!("Failed to decode print portal response: {e}"))
    }

    async fn pre_subscribe_for_token(
        conn: &Connection,
        handle_token: &str,
    ) -> Result<Option<(String, SignalStream<'static>)>, String> {
        let Some(unique_name) = conn.unique_name() else {
            return Ok(None);
        };
        let expected_path = predicted_request_path(unique_name.as_str(), handle_token);
        let stream = subscribe_portal_response(conn, &expected_path).await?;
        Ok(Some((expected_path, stream)))
    }

    async fn prepare_print_dialog(
        conn: &Connection,
        portal: &Proxy<'_>,
        title: &str,
        landscape: bool,
    ) -> Result<Option<u32>, String> {
        let prepare_token = unique_token("prepare");
        let pre_subscribed = pre_subscribe_for_token(conn, &prepare_token).await?;

        let mut prepare_opts: HashMap<&str, Variant<'_>> = HashMap::new();
        prepare_opts.insert("handle_token", Variant::from(prepare_token.as_str()));
        prepare_opts.insert("modal", Variant::from(true));

        let prepare_path: OwnedObjectPath = portal
            .call(
                "PreparePrint",
                &(
                    "",
                    title,
                    default_print_settings(landscape),
                    default_letter_page_setup(),
                    prepare_opts,
                ),
            )
            .await
            .map_err(|e| format!("Failed to open the native print dialog: {e}"))?;

        let (code, results) = await_portal_response(conn, pre_subscribed, &prepare_path).await?;
        match interpret_portal_response(code, "Print dialog")? {
            PortalResponse::Cancelled => Ok(None),
            PortalResponse::Succeeded => Ok(Some(extract_print_token(&results)?)),
        }
    }

    async fn submit_print_job(
        conn: &Connection,
        portal: &Proxy<'_>,
        title: &str,
        token: u32,
        temp_pdf: &TempPdfFile,
    ) -> Result<PrintOutcome, String> {
        let print_handle_token = unique_token("print");
        let pre_subscribed = pre_subscribe_for_token(conn, &print_handle_token).await?;

        let mut print_opts: HashMap<&str, Variant<'_>> = HashMap::new();
        print_opts.insert("handle_token", Variant::from(print_handle_token.as_str()));
        print_opts.insert("token", Variant::from(token));
        print_opts.insert("modal", Variant::from(true));

        let print_path: OwnedObjectPath = portal
            .call(
                "Print",
                &("", title, Fd::from(temp_pdf.file.as_fd()), print_opts),
            )
            .await
            .map_err(|e| format!("Failed to submit print job: {e}"))?;

        let (code, _results) = await_portal_response(conn, pre_subscribed, &print_path).await?;
        match interpret_portal_response(code, "Print job")? {
            PortalResponse::Succeeded => Ok(PrintOutcome::Printed),
            PortalResponse::Cancelled => Ok(PrintOutcome::Cancelled),
        }
    }

    async fn print_pdf_on_connection(
        conn: &Connection,
        title: &str,
        landscape: bool,
        pdf_bytes: Vec<u8>,
        temp_dir: &Path,
    ) -> Result<PrintOutcome, String> {
        let portal: Proxy<'_> = ProxyBuilder::new(conn)
            .destination(PORTAL_BUS_NAME)
            .path(PORTAL_OBJECT_PATH)
            .interface(PORTAL_PRINT_INTERFACE)
            .cache_properties(CacheProperties::No)
            .build()
            .await
            .map_err(|e| format!("Desktop print portal is unavailable: {e}"))?;

        let Some(token) = prepare_print_dialog(conn, &portal, title, landscape).await? else {
            return Ok(PrintOutcome::Cancelled);
        };

        let temp_pdf = write_temp_pdf_in(temp_dir, &pdf_bytes)?;
        drop(pdf_bytes);

        submit_print_job(conn, &portal, title, token, &temp_pdf).await
    }

    async fn print_report_on_connection(
        conn: &Connection,
        report: &PaginatedReport,
        temp_dir: &Path,
    ) -> Result<PrintOutcome, String> {
        let pdf_bytes = render_report_pdf(report);
        print_pdf_on_connection(conn, report.title.as_str(), false, pdf_bytes, temp_dir).await
    }

    pub fn print_report_linux(report: &PaginatedReport) -> Result<PrintOutcome, String> {
        let temp_dir = std::env::temp_dir();
        zbus::block_on(async {
            let conn = Connection::session()
                .await
                .map_err(|e| format!("Failed to connect to desktop session bus: {e}"))?;
            print_report_on_connection(&conn, report, &temp_dir).await
        })
    }

    pub fn print_cards_linux(deck: &WindshieldCardDeck) -> Result<PrintOutcome, String> {
        let temp_dir = std::env::temp_dir();
        let pdf_bytes = render_cards_pdf(deck);
        zbus::block_on(async {
            let conn = Connection::session()
                .await
                .map_err(|e| format!("Failed to connect to desktop session bus: {e}"))?;
            print_pdf_on_connection(&conn, deck.title.as_str(), true, pdf_bytes, &temp_dir).await
        })
    }

    #[cfg(test)]
    mod tests {
        use std::io::{BufRead, BufReader, Read};
        use std::os::unix::fs::PermissionsExt;
        use std::process::{Child, Command, Stdio};
        use std::sync::{Arc, Mutex, mpsc};
        use std::task::{Poll, Waker};
        use std::time::Duration;

        use zbus::connection::Builder as ConnectionBuilder;
        use zbus::{OwnedFd, interface};

        use super::*;
        use crate::reports::{
            ColumnSpec, PageSpec, ReportKind, ReportTable, TextAlign, paginate_report,
        };

        fn sample_report() -> PaginatedReport {
            let table = ReportTable {
                kind: ReportKind::RegisteredOwners,
                title: "Registered Owners".to_string(),
                sort: ReportKind::RegisteredOwners.default_sort(),
                filter_summary: None,
                columns: vec![ColumnSpec {
                    label: "Owner Name",
                    width_pt: 200.0,
                    align: TextAlign::Left,
                }],
                rows: vec![vec!["Doe, Jane".to_string()]],
                totals_row: vec!["Total (1)".to_string()],
                footer_left: "Spring Show - 06/15/2026".to_string(),
                footer_right: "06/15/2026 9:00 AM".to_string(),
            };
            paginate_report(&table, PageSpec::US_LETTER_PORTRAIT)
        }

        struct PrivateSessionBus {
            address: String,
            child: Child,
        }

        impl PrivateSessionBus {
            fn start() -> Self {
                let mut child = Command::new("dbus-daemon")
                    .args(["--session", "--nofork", "--nopidfile", "--print-address=1"])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn()
                    .expect("dbus-daemon should be available for Linux D-Bus tests");
                let stdout = child.stdout.take().expect("dbus-daemon stdout piped");
                let mut reader = BufReader::new(stdout);
                let mut address = String::new();
                reader
                    .read_line(&mut address)
                    .expect("should read dbus-daemon address");
                let address = address.trim().to_string();
                assert!(!address.is_empty(), "dbus-daemon returned empty address");
                Self { address, child }
            }
        }

        impl Drop for PrivateSessionBus {
            fn drop(&mut self) {
                let _ = self.child.kill();
                let _ = self.child.wait();
            }
        }

        struct WakeQueue<T> {
            inner: Arc<Mutex<WakeQueueState<T>>>,
        }

        impl<T> Clone for WakeQueue<T> {
            fn clone(&self) -> Self {
                Self {
                    inner: Arc::clone(&self.inner),
                }
            }
        }

        impl<T> Default for WakeQueue<T> {
            fn default() -> Self {
                Self {
                    inner: Arc::new(Mutex::new(WakeQueueState::default())),
                }
            }
        }

        struct WakeQueueState<T> {
            items: std::collections::VecDeque<T>,
            closed: bool,
            waker: Option<Waker>,
        }

        impl<T> Default for WakeQueueState<T> {
            fn default() -> Self {
                Self {
                    items: std::collections::VecDeque::new(),
                    closed: false,
                    waker: None,
                }
            }
        }

        impl<T> WakeQueue<T> {
            fn push(&self, item: T) {
                let mut state = self.inner.lock().unwrap();
                state.items.push_back(item);
                if let Some(waker) = state.waker.take() {
                    waker.wake();
                }
            }

            fn close(&self) {
                let mut state = self.inner.lock().unwrap();
                state.closed = true;
                if let Some(waker) = state.waker.take() {
                    waker.wake();
                }
            }

            async fn next(&self) -> Option<T> {
                poll_fn(|cx| {
                    let mut state = self.inner.lock().unwrap();
                    if let Some(item) = state.items.pop_front() {
                        Poll::Ready(Some(item))
                    } else if state.closed {
                        Poll::Ready(None)
                    } else {
                        state.waker = Some(cx.waker().clone());
                        Poll::Pending
                    }
                })
                .await
            }
        }

        struct PendingResponse {
            destination: String,
            path: String,
            code: u32,
            results: HashMap<String, OwnedVariant>,
        }

        #[derive(Clone)]
        struct MockPortalBehavior {
            prepare_code: u32,
            prepare_token: Option<OwnedVariant>,
            print_code: u32,
            emit_before_reply: bool,
            response_delay: Duration,
        }

        #[derive(Default)]
        struct MockPortalState {
            prepare_calls: usize,
            print_calls: usize,
            received_pdf: Option<Vec<u8>>,
            received_token: Option<u32>,
        }

        struct MockPrintPortal {
            behavior: MockPortalBehavior,
            state: Arc<Mutex<MockPortalState>>,
            delayed_queue: WakeQueue<PendingResponse>,
        }

        impl MockPrintPortal {
            fn request_path_for(
                sender: &str,
                options: &HashMap<String, OwnedVariant>,
                fallback: &str,
            ) -> OwnedObjectPath {
                let token = options
                    .get("handle_token")
                    .and_then(|v| <&str>::try_from(v).ok())
                    .unwrap_or(fallback);
                OwnedObjectPath::try_from(predicted_request_path(sender, token))
                    .expect("valid request object path")
            }

            async fn dispatch_response(
                &self,
                conn: &Connection,
                sender: String,
                path: &OwnedObjectPath,
                code: u32,
                results: HashMap<String, OwnedVariant>,
            ) {
                if self.behavior.emit_before_reply {
                    conn.emit_signal(
                        Some(sender.as_str()),
                        path.as_str(),
                        PORTAL_REQUEST_INTERFACE,
                        "Response",
                        &(code, results),
                    )
                    .await
                    .expect("mock portal should emit immediate Response");
                } else {
                    let queue = self.delayed_queue.clone();
                    let delay = self.behavior.response_delay;
                    let pending = PendingResponse {
                        destination: sender,
                        path: path.as_str().to_string(),
                        code,
                        results,
                    };
                    std::thread::spawn(move || {
                        if !delay.is_zero() {
                            std::thread::sleep(delay);
                        }
                        queue.push(pending);
                    });
                }
            }
        }

        #[interface(name = "org.freedesktop.portal.Print")]
        impl MockPrintPortal {
            #[allow(clippy::too_many_arguments)]
            async fn prepare_print(
                &self,
                _parent_window: &str,
                _title: &str,
                _settings: HashMap<String, OwnedVariant>,
                _page_setup: HashMap<String, OwnedVariant>,
                options: HashMap<String, OwnedVariant>,
                #[zbus(header)] header: zbus::message::Header<'_>,
                #[zbus(connection)] conn: &Connection,
            ) -> zbus::fdo::Result<OwnedObjectPath> {
                self.state.lock().unwrap().prepare_calls += 1;
                let sender = header
                    .sender()
                    .expect("bus call should have sender")
                    .as_str()
                    .to_string();
                let path = Self::request_path_for(&sender, &options, "prepare");

                let mut results = HashMap::new();
                if let Some(ref token) = self.behavior.prepare_token {
                    results.insert("token".to_string(), token.try_clone().unwrap());
                }
                self.dispatch_response(conn, sender, &path, self.behavior.prepare_code, results)
                    .await;
                Ok(path)
            }

            async fn print(
                &self,
                _parent_window: &str,
                _title: &str,
                fd: OwnedFd,
                options: HashMap<String, OwnedVariant>,
                #[zbus(header)] header: zbus::message::Header<'_>,
                #[zbus(connection)] conn: &Connection,
            ) -> zbus::fdo::Result<OwnedObjectPath> {
                let mut file = File::from(std::os::fd::OwnedFd::from(fd));
                let mut bytes = Vec::new();
                file.read_to_end(&mut bytes)
                    .expect("mock portal should read PDF from passed FD");
                let token = options.get("token").and_then(|v| u32::try_from(v).ok());

                {
                    let mut st = self.state.lock().unwrap();
                    st.print_calls += 1;
                    st.received_pdf = Some(bytes);
                    st.received_token = token;
                }

                let sender = header
                    .sender()
                    .expect("bus call should have sender")
                    .as_str()
                    .to_string();
                let path = Self::request_path_for(&sender, &options, "print");
                self.dispatch_response(
                    conn,
                    sender,
                    &path,
                    self.behavior.print_code,
                    HashMap::new(),
                )
                .await;
                Ok(path)
            }
        }

        fn run_with_mock_portal(
            behavior: MockPortalBehavior,
            report: &PaginatedReport,
            temp_dir: &Path,
        ) -> (Result<PrintOutcome, String>, MockPortalState) {
            let bus = PrivateSessionBus::start();
            let state = Arc::new(Mutex::new(MockPortalState::default()));
            let delayed_queue = WakeQueue::<PendingResponse>::default();
            let (ready_tx, ready_rx) = mpsc::channel::<()>();

            let server_addr = bus.address.clone();
            let server_state = Arc::clone(&state);
            let server_queue = delayed_queue.clone();
            let server_handle = std::thread::spawn(move || {
                zbus::block_on(async {
                    let portal = MockPrintPortal {
                        behavior,
                        state: server_state,
                        delayed_queue: server_queue.clone(),
                    };
                    let conn = ConnectionBuilder::address(server_addr.as_str())
                        .name(PORTAL_BUS_NAME)
                        .serve_at(PORTAL_OBJECT_PATH, portal)
                        .build()
                        .await
                        .expect("mock portal connection should start");
                    ready_tx.send(()).expect("signal mock portal ready");

                    while let Some(pending) = server_queue.next().await {
                        let _ = conn
                            .emit_signal(
                                Some(pending.destination.as_str()),
                                pending.path.as_str(),
                                PORTAL_REQUEST_INTERFACE,
                                "Response",
                                &(pending.code, pending.results),
                            )
                            .await;
                    }
                });
            });

            ready_rx
                .recv_timeout(Duration::from_secs(5))
                .expect("mock portal should become ready");

            let outcome = zbus::block_on(async {
                let conn = ConnectionBuilder::address(bus.address.as_str())
                    .build()
                    .await
                    .expect("client should connect to private bus");
                print_report_on_connection(&conn, report, temp_dir).await
            });

            delayed_queue.close();
            server_handle.join().expect("mock portal thread finished");
            let final_state = std::mem::take(&mut *state.lock().unwrap());
            (outcome, final_state)
        }

        #[test]
        fn portal_round_trip_handles_immediate_response_and_passes_pdf_fd() {
            let report = sample_report();
            let expected_pdf = render_report_pdf(&report);
            let temp_dir = tempfile::tempdir().expect("isolated temp dir");

            let (outcome, state) = run_with_mock_portal(
                MockPortalBehavior {
                    prepare_code: 0,
                    prepare_token: Some(OwnedVariant::from(42_u32)),
                    print_code: 0,
                    emit_before_reply: true,
                    response_delay: Duration::ZERO,
                },
                &report,
                temp_dir.path(),
            );

            assert_eq!(outcome, Ok(PrintOutcome::Printed));
            assert_eq!(state.prepare_calls, 1);
            assert_eq!(state.print_calls, 1);
            assert_eq!(state.received_token, Some(42));
            assert_eq!(state.received_pdf.as_deref(), Some(expected_pdf.as_slice()));
            assert_eq!(
                std::fs::read_dir(temp_dir.path()).unwrap().count(),
                0,
                "temporary PDF must be cleaned up after printing"
            );
        }

        #[test]
        fn portal_round_trip_wakes_on_delayed_signal() {
            let report = sample_report();
            let temp_dir = tempfile::tempdir().expect("isolated temp dir");

            let (outcome, state) = run_with_mock_portal(
                MockPortalBehavior {
                    prepare_code: 0,
                    prepare_token: Some(OwnedVariant::from(99_u32)),
                    print_code: 0,
                    emit_before_reply: false,
                    response_delay: Duration::from_millis(25),
                },
                &report,
                temp_dir.path(),
            );

            assert_eq!(outcome, Ok(PrintOutcome::Printed));
            assert_eq!(state.received_token, Some(99));
        }

        #[test]
        fn portal_prepare_cancel_skips_print_and_writes_no_temp_pdf() {
            let report = sample_report();
            let temp_dir = tempfile::tempdir().expect("isolated temp dir");

            let (outcome, state) = run_with_mock_portal(
                MockPortalBehavior {
                    prepare_code: 1,
                    prepare_token: None,
                    print_code: 0,
                    emit_before_reply: true,
                    response_delay: Duration::ZERO,
                },
                &report,
                temp_dir.path(),
            );

            assert_eq!(outcome, Ok(PrintOutcome::Cancelled));
            assert_eq!(state.prepare_calls, 1);
            assert_eq!(state.print_calls, 0);
            assert_eq!(
                std::fs::read_dir(temp_dir.path()).unwrap().count(),
                0,
                "cancelled dialog must not leave a temp PDF behind"
            );
        }

        #[test]
        fn portal_reports_prepare_failure_and_print_cancel_and_error() {
            let report = sample_report();
            let temp_dir = tempfile::tempdir().expect("isolated temp dir");

            let (prepare_err, _) = run_with_mock_portal(
                MockPortalBehavior {
                    prepare_code: 2,
                    prepare_token: None,
                    print_code: 0,
                    emit_before_reply: true,
                    response_delay: Duration::ZERO,
                },
                &report,
                temp_dir.path(),
            );
            assert!(prepare_err.is_err());

            let (print_cancel, _) = run_with_mock_portal(
                MockPortalBehavior {
                    prepare_code: 0,
                    prepare_token: Some(OwnedVariant::from(7_u32)),
                    print_code: 1,
                    emit_before_reply: true,
                    response_delay: Duration::ZERO,
                },
                &report,
                temp_dir.path(),
            );
            assert_eq!(print_cancel, Ok(PrintOutcome::Cancelled));

            let (print_err, _) = run_with_mock_portal(
                MockPortalBehavior {
                    prepare_code: 0,
                    prepare_token: Some(OwnedVariant::from(7_u32)),
                    print_code: 2,
                    emit_before_reply: true,
                    response_delay: Duration::ZERO,
                },
                &report,
                temp_dir.path(),
            );
            assert!(print_err.is_err());
        }

        #[test]
        fn extract_print_token_distinguishes_missing_and_wrong_type() {
            let mut results = HashMap::new();
            results.insert("token".to_string(), OwnedVariant::from(7_u32));
            assert_eq!(extract_print_token(&results), Ok(7));

            let empty = HashMap::new();
            let missing_err = extract_print_token(&empty).unwrap_err();
            assert!(missing_err.contains("did not return a print token"));

            let mut wrong_type = HashMap::new();
            wrong_type.insert(
                "token".to_string(),
                OwnedVariant::try_from(Variant::from("not-a-u32")).unwrap(),
            );
            let type_err = extract_print_token(&wrong_type).unwrap_err();
            assert!(type_err.contains("invalid print token"));
        }

        #[test]
        fn temp_pdf_uses_owner_only_permissions_and_cleans_up_on_drop() {
            let temp_dir = tempfile::tempdir().expect("isolated temp dir");
            let payload = b"%PDF-1.4\n%%EOF\n";
            let mut temp =
                write_temp_pdf_in(temp_dir.path(), payload).expect("temp pdf should be created");
            let path = temp.path.clone();

            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "temp PDF must be owner-only (0600)");

            let mut read_back = Vec::new();
            temp.file.read_to_end(&mut read_back).unwrap();
            assert_eq!(
                read_back, payload,
                "file handle must be rewound to offset 0"
            );

            drop(temp);
            assert!(!path.exists(), "temp pdf must be removed on drop");
        }

        #[test]
        fn predicted_request_path_formats_dbus_unique_name_and_unique_tokens_differ() {
            assert_eq!(
                predicted_request_path(":1.42", "prepare_123"),
                "/org/freedesktop/portal/desktop/request/1_42/prepare_123"
            );
            let first = unique_token("prepare");
            let second = unique_token("prepare");
            assert_ne!(first, second);
            assert!(first.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
        }
    }
}

// ============================================================================
// macOS backend (PDF handoff to native print workflow)
// ============================================================================

#[cfg(target_os = "macos")]
mod macos {
    use std::fs::File;
    use std::io::Write;
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::cards::{WindshieldCardDeck, render_cards_pdf};
    use crate::print_backend::PrintOutcome;
    use crate::reports::{PaginatedReport, render_report_pdf};

    fn open_pdf_in_preview(
        pdf_bytes: &[u8],
        prefix: &str,
        label: &str,
    ) -> Result<PrintOutcome, String> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path =
            std::env::temp_dir().join(format!("{prefix}_{}_{nanos}.pdf", std::process::id()));
        let mut file =
            File::create(&path).map_err(|e| format!("Failed to create temporary {label}: {e}"))?;
        file.write_all(pdf_bytes)
            .map_err(|e| format!("Failed to write temporary {label}: {e}"))?;

        let status = Command::new("open")
            .arg("-a")
            .arg("Preview")
            .arg(&path)
            .status()
            .map_err(|e| format!("Failed to launch Preview for printing: {e}"))?;
        if status.success() {
            Ok(PrintOutcome::Printed)
        } else {
            Err(format!("Preview failed to open the {label} for printing."))
        }
    }

    pub fn print_report_macos(report: &PaginatedReport) -> Result<PrintOutcome, String> {
        let pdf_bytes = render_report_pdf(report);
        open_pdf_in_preview(&pdf_bytes, "car_show_report", "report")
    }

    pub fn print_cards_macos(deck: &WindshieldCardDeck) -> Result<PrintOutcome, String> {
        let pdf_bytes = render_cards_pdf(deck);
        open_pdf_in_preview(&pdf_bytes, "car_show_cards", "windshield cards")
    }
}
