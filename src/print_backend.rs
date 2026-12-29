//! Native cross-platform print dialog and report rendering backends.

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

#[cfg(target_os = "windows")]
fn platform_print_report(report: &PaginatedReport) -> Result<PrintOutcome, String> {
    win32::print_report_win32(report)
}

#[cfg(target_os = "linux")]
fn platform_print_report(report: &PaginatedReport) -> Result<PrintOutcome, String> {
    linux::print_report_linux(report)
}

#[cfg(target_os = "macos")]
fn platform_print_report(report: &PaginatedReport) -> Result<PrintOutcome, String> {
    macos::print_report_macos(report)
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn platform_print_report(_report: &PaginatedReport) -> Result<PrintOutcome, String> {
    Err("Native printing is not supported on this operating system.".to_string())
}

// ============================================================================
// Windows backend (Win32 PrintDlgW + GDI vector rendering)
// ============================================================================

#[cfg(target_os = "windows")]
mod win32 {
    use std::ffi::c_void;
    use std::ptr;

    use crate::print_backend::PrintOutcome;
    use crate::reports::{
        BODY_FONT_SIZE_PT, BODY_LINE_HEIGHT_PT, BODY_PADDING_Y_PT, CELL_PADDING_X_PT,
        FOOTER_AREA_HEIGHT_PT, FOOTER_FONT_SIZE_PT, HEADER_FONT_SIZE_PT, HEADER_LINE_HEIGHT_PT,
        HEADER_PADDING_Y_PT, PaginatedReport, ReportPage, TITLE_BLOCK_HEIGHT_PT,
        TITLE_FONT_SIZE_PT, TextAlign,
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

    fn create_letter_portrait_devmode() -> Hglobal {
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
                (*ptr_raw).dm_orientation = DMORIENT_PORTRAIT;
                (*ptr_raw).dm_paper_size = DMPAPER_LETTER;
                GlobalUnlock(hmem);
            }
        }
        hmem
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

        // Header band
        let header_top_pt = top_pt + TITLE_BLOCK_HEIGHT_PT;
        let header_bottom_pt = header_top_pt + page.header_height_pt;
        let header_top_px = pt_to_px_y(header_top_pt, dpi_y, phys_offset_y);
        let header_bottom_px = pt_to_px_y(header_bottom_pt, dpi_y, phys_offset_y);

        fill_rect_color(
            hdc,
            left_px,
            header_top_px,
            table_right_px,
            header_bottom_px,
            rgb(235, 235, 235),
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
        for row in &page.rows {
            let row_bottom_pt = cursor_y_pt + row.height_pt;
            let row_top_px = pt_to_px_y(cursor_y_pt, dpi_y, phys_offset_y);
            let row_bottom_px = pt_to_px_y(row_bottom_pt, dpi_y, phys_offset_y);

            if row.is_totals {
                fill_rect_color(
                    hdc,
                    left_px,
                    row_top_px,
                    table_right_px,
                    row_bottom_px,
                    rgb(242, 242, 242),
                );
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
}

// ============================================================================
// Linux backend (XDG Desktop Portal `org.freedesktop.portal.Print` via zbus)
// ============================================================================

#[cfg(target_os = "linux")]
mod linux {
    use std::collections::HashMap;
    use std::fs::File;
    use std::future::poll_fn;
    use std::io::Write;
    use std::os::fd::AsFd;
    use std::path::PathBuf;
    use std::pin::Pin;
    use std::time::{SystemTime, UNIX_EPOCH};

    use futures_core::Stream;
    use zbus::{Connection, Fd, OwnedObjectPath, OwnedVariant, Proxy, Variant};

    use crate::print_backend::PrintOutcome;
    use crate::reports::{PaginatedReport, render_report_pdf};

    struct TempPdfFile {
        path: PathBuf,
    }

    impl Drop for TempPdfFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }

    fn unique_token(prefix: &str) -> String {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        format!("{prefix}_{}_{nanos}", std::process::id())
    }

    fn write_temp_pdf(pdf_bytes: &[u8]) -> Result<TempPdfFile, String> {
        let path = std::env::temp_dir().join(format!("{}.pdf", unique_token("car_show_report")));
        let mut file =
            File::create(&path).map_err(|e| format!("Failed to create temporary report: {e}"))?;
        file.write_all(pdf_bytes)
            .map_err(|e| format!("Failed to write temporary report: {e}"))?;
        Ok(TempPdfFile { path })
    }

    async fn next_stream_item<S: Stream + Unpin>(stream: &mut S) -> Option<S::Item> {
        poll_fn(|cx| Pin::new(&mut *stream).poll_next(cx)).await
    }

    fn extract_print_token(results: &HashMap<String, OwnedVariant>) -> Result<u32, String> {
        results
            .get("token")
            .and_then(|v| u32::try_from(v).ok())
            .ok_or_else(|| "Print portal did not return a print token.".to_string())
    }

    fn map_print_response_code(code: u32) -> Result<PrintOutcome, String> {
        match code {
            0 => Ok(PrintOutcome::Printed),
            1 => Ok(PrintOutcome::Cancelled),
            other => Err(format!("Print job failed (code {other}).")),
        }
    }

    async fn wait_portal_response(
        conn: &Connection,
        request_path: &OwnedObjectPath,
    ) -> Result<(u32, HashMap<String, OwnedVariant>), String> {
        let proxy = Proxy::new(
            conn,
            "org.freedesktop.portal.Desktop",
            request_path,
            "org.freedesktop.portal.Request",
        )
        .await
        .map_err(|e| format!("Failed to subscribe to print portal response: {e}"))?;

        let mut stream = proxy
            .receive_signal("Response")
            .await
            .map_err(|e| format!("Failed to listen for print portal response: {e}"))?;
        let msg = next_stream_item(&mut stream)
            .await
            .ok_or_else(|| "Print portal closed before responding.".to_string())?;
        msg.body()
            .deserialize::<(u32, HashMap<String, OwnedVariant>)>()
            .map_err(|e| format!("Failed to decode print portal response: {e}"))
    }

    pub fn print_report_linux(report: &PaginatedReport) -> Result<PrintOutcome, String> {
        let pdf_bytes = render_report_pdf(report);
        let temp_pdf = write_temp_pdf(&pdf_bytes)?;

        zbus::block_on(async {
            let conn = Connection::session()
                .await
                .map_err(|e| format!("Failed to connect to desktop session bus: {e}"))?;
            let portal = Proxy::new(
                &conn,
                "org.freedesktop.portal.Desktop",
                "/org/freedesktop/portal/desktop",
                "org.freedesktop.portal.Print",
            )
            .await
            .map_err(|e| format!("Desktop print portal is unavailable: {e}"))?;

            let mut settings: HashMap<&str, Variant<'_>> = HashMap::new();
            settings.insert("orientation", Variant::from("portrait"));
            let mut page_setup: HashMap<&str, Variant<'_>> = HashMap::new();
            page_setup.insert("PPDName", Variant::from("Letter"));
            page_setup.insert("Width", Variant::from(215.9_f64));
            page_setup.insert("Height", Variant::from(279.4_f64));
            page_setup.insert("MarginTop", Variant::from(12.7_f64));
            page_setup.insert("MarginBottom", Variant::from(12.7_f64));
            page_setup.insert("MarginLeft", Variant::from(12.7_f64));
            page_setup.insert("MarginRight", Variant::from(12.7_f64));

            let prepare_token = unique_token("prepare");
            let mut prepare_opts: HashMap<&str, Variant<'_>> = HashMap::new();
            prepare_opts.insert("handle_token", Variant::from(prepare_token.as_str()));
            prepare_opts.insert("modal", Variant::from(true));

            let prepare_path: OwnedObjectPath = portal
                .call(
                    "PreparePrint",
                    &(
                        "",
                        report.title.as_str(),
                        settings,
                        page_setup,
                        prepare_opts,
                    ),
                )
                .await
                .map_err(|e| format!("Failed to open the native print dialog: {e}"))?;

            let (prepare_code, prepare_results) =
                wait_portal_response(&conn, &prepare_path).await?;
            if prepare_code == 1 {
                return Ok(PrintOutcome::Cancelled);
            }
            if prepare_code != 0 {
                return Err(format!("Print dialog failed (code {prepare_code})."));
            }

            let token = extract_print_token(&prepare_results)?;

            let file = File::open(&temp_pdf.path)
                .map_err(|e| format!("Failed to reopen temporary report for printing: {e}"))?;
            let print_token = unique_token("print");
            let mut print_opts: HashMap<&str, Variant<'_>> = HashMap::new();
            print_opts.insert("handle_token", Variant::from(print_token.as_str()));
            print_opts.insert("token", Variant::from(token));
            print_opts.insert("modal", Variant::from(true));

            let print_path: OwnedObjectPath = portal
                .call(
                    "Print",
                    &(
                        "",
                        report.title.as_str(),
                        Fd::from(file.as_fd()),
                        print_opts,
                    ),
                )
                .await
                .map_err(|e| format!("Failed to submit print job: {e}"))?;

            let (print_code, _results) = wait_portal_response(&conn, &print_path).await?;
            map_print_response_code(print_code)
        })
    }

    #[cfg(test)]
    mod tests {
        use std::collections::VecDeque;
        use std::task::{Context, Poll};

        use super::*;

        struct VecStream<T>(VecDeque<T>);

        impl<T: Unpin> Stream for VecStream<T> {
            type Item = T;

            fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<T>> {
                Poll::Ready(self.0.pop_front())
            }
        }

        #[test]
        fn block_on_polls_stream_items_until_closed() {
            let mut stream = VecStream(VecDeque::from([42_u32, 99_u32]));
            let (first, second, third) = zbus::block_on(async {
                let first = next_stream_item(&mut stream).await;
                let second = next_stream_item(&mut stream).await;
                let third = next_stream_item(&mut stream).await;
                (first, second, third)
            });
            assert_eq!(first, Some(42));
            assert_eq!(second, Some(99));
            assert_eq!(third, None);
        }

        #[test]
        fn extract_print_token_handles_valid_missing_and_wrong_type() {
            let mut results = HashMap::new();
            results.insert("token".to_string(), OwnedVariant::from(7_u32));
            assert_eq!(extract_print_token(&results), Ok(7));

            let empty = HashMap::new();
            assert_eq!(
                extract_print_token(&empty),
                Err("Print portal did not return a print token.".to_string())
            );

            let mut wrong_type = HashMap::new();
            wrong_type.insert(
                "token".to_string(),
                OwnedVariant::try_from(Variant::from("not-a-u32")).unwrap(),
            );
            assert_eq!(
                extract_print_token(&wrong_type),
                Err("Print portal did not return a print token.".to_string())
            );
        }

        #[test]
        fn map_print_response_code_maps_success_cancel_and_error() {
            assert_eq!(map_print_response_code(0), Ok(PrintOutcome::Printed));
            assert_eq!(map_print_response_code(1), Ok(PrintOutcome::Cancelled));
            assert_eq!(
                map_print_response_code(2),
                Err("Print job failed (code 2).".to_string())
            );
        }

        #[test]
        fn write_temp_pdf_writes_bytes_and_cleans_up_on_drop() {
            let payload = b"%PDF-1.4\n%%EOF\n";
            let temp = write_temp_pdf(payload).expect("temp pdf should be created");
            let path = temp.path.clone();
            assert_eq!(
                std::fs::read(&path).expect("temp pdf should be readable"),
                payload
            );
            drop(temp);
            assert!(!path.exists(), "temp pdf should be removed on drop");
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

    use crate::print_backend::PrintOutcome;
    use crate::reports::{PaginatedReport, render_report_pdf};

    pub fn print_report_macos(report: &PaginatedReport) -> Result<PrintOutcome, String> {
        let pdf_bytes = render_report_pdf(report);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!(
            "car_show_report_{}_{nanos}.pdf",
            std::process::id()
        ));
        let mut file =
            File::create(&path).map_err(|e| format!("Failed to create temporary report: {e}"))?;
        file.write_all(&pdf_bytes)
            .map_err(|e| format!("Failed to write temporary report: {e}"))?;

        let status = Command::new("open")
            .arg("-a")
            .arg("Preview")
            .arg(&path)
            .status()
            .map_err(|e| format!("Failed to launch Preview for printing: {e}"))?;
        if status.success() {
            Ok(PrintOutcome::Printed)
        } else {
            Err("Preview failed to open the report for printing.".to_string())
        }
    }
}
