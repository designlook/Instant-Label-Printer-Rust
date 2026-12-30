static mut UI_FONT: H = null_mut();
static mut UI_HEADING_FONT: H = null_mut();
static mut UI_TEXT_HEADING: H = null_mut();
static mut UI_PREVIEW_HEADING: H = null_mut();
static mut UI_SETTINGS: H = null_mut();
static mut UI_MAIN: H = null_mut();
static mut UI_LEFT: i32 = 0;
static mut UI_WIDTH: i32 = 0;
static mut UI_HEIGHT: i32 = 0;
#[link(name = "user32")]
extern "system" {
    fn SetWindowPos(w: H, after: H, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
}
unsafe fn ui_font() -> H {
    if UI_FONT.is_null() {
        UI_FONT = CreateFontW(
            -16,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
    }
    if UI_FONT.is_null() {
        GetStockObject(17)
    } else {
        UI_FONT
    }
}
unsafe fn ui_create(w: H, inst: H) {
    UI_MAIN = w;
    UI_HEADING_FONT = CreateFontW(
        -19,
        0,
        0,
        0,
        600,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        wide("Segoe UI").as_ptr(),
    );
    UI_TEXT_HEADING = child(w, "STATIC", "2. Label text", 0, 0, inst);
    UI_PREVIEW_HEADING = child(w, "STATIC", "Live preview (approximate)", 0, 0, inst);
    let heading = if UI_HEADING_FONT.is_null() {
        ui_font()
    } else {
        UI_HEADING_FONT
    };
    for h in [HINT, UI_TEXT_HEADING, UI_PREVIEW_HEADING] {
        SendMessageW(h, 0x30, heading as usize, 1);
    }
    SetWindowTextW(SPLIT_LABEL, wide("Templates").as_ptr());
    SetWindowTextW(BUTTON, wide("Print label").as_ptr());
    UI_SETTINGS = child(
        w,
        "BUTTON",
        "⚙ Printer properties...",
        0x00010000,
        121,
        inst,
    );
    let order = [
        UI_SETTINGS,
        SIZE_BOX,
        ORIENT_BOX,
        ALIGN_BOX,
        DATE_BOX,
        GAL[0],
        GAL[1],
        GAL[2],
        GAL[3],
        GAL[4],
        GAL[5],
        GAL[6],
        GAL[7],
        GAL[8],
        BORDER_BOX,
        PAD_EDIT,
        WIDTH_EDIT,
        MARGIN_EDIT[0],
        MARGIN_EDIT[1],
        MARGIN_EDIT[2],
        MARGIN_EDIT[3],
        TOP_EDIT,
        QR_CHECK[0],
        SEC_BUTTON[0],
        FONT_MINUS[0],
        FONT_PLUS[0],
        EDIT,
        QR_CHECK[1],
        SEC_BUTTON[1],
        FONT_MINUS[1],
        FONT_PLUS[1],
        FOOT_EDIT,
        QR_CHECK[2],
        SEC_BUTTON[2],
        FONT_MINUS[2],
        FONT_PLUS[2],
        BUTTON,
    ];
    let mut after: H = null_mut();
    for h in order {
        SetWindowPos(h, after, 0, 0, 0, 0, 0x13);
        after = h;
    }
}
unsafe fn ui_layout(left: i32, width: i32, height: i32) {
    UI_LEFT = left;
    UI_WIDTH = width;
    UI_HEIGHT = height;
    let content = (left - 40).max(1);
    let size_w = (left - 270).max(200);
    MoveWindow(HINT, 20, 14, (left - 260).max(1), 26, 1);
    MoveWindow(UI_SETTINGS, (left - 230).max(20), 10, 210, 34, 1);
    MoveWindow(SIZE_LABEL, 20, 50, size_w, 22, 1);
    MoveWindow(SIZE_BOX, 20, 74, size_w, 240, 1);
    MoveWindow(ORIENT_LABEL, left - 230, 50, 210, 22, 1);
    MoveWindow(ORIENT_BOX, left - 230, 74, 210, 200, 1);
    MoveWindow(ALIGN_LABEL, 20, 122, 220, 22, 1);
    MoveWindow(ALIGN_BOX, 20, 146, 220, 180, 1);
    MoveWindow(DATE_LABEL, 260, 122, (left - 280).max(1), 22, 1);
    MoveWindow(DATE_BOX, 260, 146, (left - 280).max(1), 200, 1);
    MoveWindow(SPLIT_LABEL, 20, 190, content, 22, 1);
    gallery_layout(content);
    MoveWindow(BORDER_BOX, 20, 318, 210, 30, 1);
    MoveWindow(PAD_LABEL, 236, 323, 90, 24, 1);
    MoveWindow(PAD_EDIT, 330, 318, 65, 30, 1);
    MoveWindow(WIDTH_LABEL, 414, 323, 90, 24, 1);
    MoveWindow(WIDTH_EDIT, 510, 318, 65, 30, 1);
    margin_layout(content);
    MoveWindow(UI_TEXT_HEADING, 20, 420, content, 25, 1);
    let uses = template_uses(cb_sel(SPLIT_BOX));
    let (ys, hs): ([i32; 3], [i32; 3]) = match cb_sel(SPLIT_BOX) {
        5 => {
            let y = 452;
            ([0, y, 0], [0, (height - 62 - (y + 32)).max(30), 0])
        }
        6..=8 => {
            let y0 = 452;
            let rowh = ((height - 62 - y0 - 20) / 2).max(60);
            let y2 = y0 + rowh + 20;
            (
                [y0, 0, y2],
                [
                    (y2 - 20 - (y0 + 32)).max(30),
                    0,
                    (height - 62 - (y2 + 32)).max(30),
                ],
            )
        }
        _ => {
            let ys = [452, 554, height - 144];
            (ys, [50, (ys[2] - 20 - (ys[1] + 32)).max(30), 50])
        }
    };
    let rows = [
        (
            TOP_LABEL,
            QR_CHECK[0],
            SEC_BUTTON[0],
            FONT_MINUS[0],
            FONT_PLUS[0],
            TOP_EDIT,
        ),
        (
            BODY_LABEL,
            QR_CHECK[1],
            SEC_BUTTON[1],
            FONT_MINUS[1],
            FONT_PLUS[1],
            EDIT,
        ),
        (
            FOOT_LABEL,
            QR_CHECK[2],
            SEC_BUTTON[2],
            FONT_MINUS[2],
            FONT_PLUS[2],
            FOOT_EDIT,
        ),
    ];
    for (i, (label, qr, sec, minus, plus, edit)) in rows.iter().enumerate() {
        let show = if uses[i] { 5 } else { 0 };
        for h in [*label, *qr, *sec, *minus, *plus, *edit] {
            if !h.is_null() {
                ShowWindow(h, show);
            }
        }
        if !uses[i] {
            continue;
        }
        let y = ys[i];
        MoveWindow(*label, 20, y, 70, 25, 1);
        MoveWindow(*qr, 98, y - 3, 110, 30, 1);
        MoveWindow(*sec, 220, y - 3, (left - 310).max(1), 30, 1);
        MoveWindow(*minus, left - 84, y - 3, 30, 30, 1);
        MoveWindow(*plus, left - 50, y - 3, 30, 30, 1);
        MoveWindow(*edit, 20, y + 32, content, hs[i], 1);
    }
    MoveWindow(BUTTON, 20, (height - 48).max(0), 160, 34, 1);
    MoveWindow(
        UI_PREVIEW_HEADING,
        left + 12,
        14,
        (width - left - 32).max(1),
        26,
        1,
    );
    if !LIVE_HWND.is_null() {
        MoveWindow(
            LIVE_HWND,
            left + 12,
            48,
            (width - left - 32).max(1),
            (height - 64).max(1),
            1,
        );
    }
}
unsafe fn ui_cleanup() {
    if !UI_FONT.is_null() {
        DeleteObject(UI_FONT);
    }
    if !UI_HEADING_FONT.is_null() {
        DeleteObject(UI_HEADING_FONT);
    }
}
unsafe fn ui_apply_template() {
    if UI_WIDTH > 0 {
        ui_layout(UI_LEFT, UI_WIDTH, UI_HEIGHT);
        if !UI_MAIN.is_null() {
            InvalidateRect(UI_MAIN, std::ptr::null(), 1);
        }
    }
}
#[link(name = "user32")]
extern "system" {
    fn GetKeyState(key: i32) -> i16;
}
unsafe fn ui_tab_from_edit(m: &Msg) -> bool {
    if m.message != 0x100 || m.wparam != 9 || GetKeyState(0x11) < 0 || GetKeyState(0x12) < 0 {
        return false;
    }
    let back = GetKeyState(0x10) < 0;
    let uses = template_uses(cb_sel(SPLIT_BOX));
    let to = if m.hwnd == TOP_EDIT {
        if back {
            MARGIN_EDIT[3]
        } else {
            QR_CHECK[0]
        }
    } else if m.hwnd == EDIT {
        if back {
            if uses[0] {
                FONT_PLUS[0]
            } else {
                MARGIN_EDIT[3]
            }
        } else {
            QR_CHECK[1]
        }
    } else if m.hwnd == FOOT_EDIT {
        if back {
            if uses[1] {
                FONT_PLUS[1]
            } else {
                FONT_PLUS[0]
            }
        } else {
            QR_CHECK[2]
        }
    } else {
        return false;
    };
    if to.is_null() {
        return false;
    }
    SetFocus(to);
    true
}

#[link(name = "user32")]
extern "system" {
    fn GetSysColorBrush(index: i32) -> H;
}
#[link(name = "winspool")]
extern "system" {
    fn PrinterProperties(owner: H, printer: H) -> i32;
}
unsafe fn ui_printer_properties(owner: H) {
    if std::process::Command::new("rundll32.exe")
        .args([
            "printui.dll,PrintUIEntry",
            "/p",
            "/n",
            "DYMO LabelWriter 400 Turbo",
        ])
        .spawn()
        .is_err()
    {
        message(owner, "Could not open printer properties.");
    }
}

