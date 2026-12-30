static mut UI_FONT: H = null_mut();
static mut UI_LINK_FONT: H = null_mut();
static mut UI_HEADING_FONT: H = null_mut();
static mut UI_TEXT_HEADING: H = null_mut();
static mut UI_PREVIEW_HEADING: H = null_mut();
static mut UI_SETTINGS: H = null_mut();
static mut UI_ABOUT: H = null_mut();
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
unsafe fn ui_link_font() -> H {
    if UI_LINK_FONT.is_null() {
        UI_LINK_FONT = CreateFontW(
            -16,
            0,
            0,
            0,
            400,
            0,
            1,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
    }
    if UI_LINK_FONT.is_null() {
        ui_font()
    } else {
        UI_LINK_FONT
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
        "⚙ Printer",
        0x00010000,
        121,
        inst,
    );
    UI_ABOUT = child(w, "BUTTON", "ℹ", 0x00010000, 122, inst);
    let order = [
        UI_SETTINGS,
        UI_ABOUT,
        PRINTER_BOX,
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
        VBOX[0],
        SEC_BUTTON[0],
        FONT_MINUS[0],
        FONT_PLUS[0],
        EDIT,
        QR_CHECK[1],
        VBOX[1],
        SEC_BUTTON[1],
        FONT_MINUS[1],
        FONT_PLUS[1],
        FOOT_EDIT,
        QR_CHECK[2],
        VBOX[2],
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
    MoveWindow(HINT, 20, 14, 150, 26, 1);
    MoveWindow(PRINTER_LABEL, 178, 16, 55, 22, 1);
    MoveWindow(PRINTER_BOX, 236, 10, (left - 359).max(170), 240, 1);
    MoveWindow(UI_SETTINGS, (left - 115).max(20), 10, 95, 34, 1);
    MoveWindow(UI_ABOUT, (width - 56).max(left + 20), 12, 36, 32, 1);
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
            VLABEL[0],
            VBOX[0],
            SEC_BUTTON[0],
            FONT_MINUS[0],
            FONT_PLUS[0],
            TOP_EDIT,
        ),
        (
            BODY_LABEL,
            QR_CHECK[1],
            VLABEL[1],
            VBOX[1],
            SEC_BUTTON[1],
            FONT_MINUS[1],
            FONT_PLUS[1],
            EDIT,
        ),
        (
            FOOT_LABEL,
            QR_CHECK[2],
            VLABEL[2],
            VBOX[2],
            SEC_BUTTON[2],
            FONT_MINUS[2],
            FONT_PLUS[2],
            FOOT_EDIT,
        ),
    ];
    for (i, (label, qr, vlab, vbox, sec, minus, plus, edit)) in rows.iter().enumerate() {
        let show = if uses[i] { 5 } else { 0 };
        for h in [*label, *qr, *vlab, *vbox, *sec, *minus, *plus, *edit] {
            if !h.is_null() {
                ShowWindow(h, show);
            }
        }
        if !uses[i] {
            continue;
        }
        let y = ys[i];
        MoveWindow(*label, 20, y, 50, 25, 1);
        MoveWindow(*qr, 74, y - 3, 86, 30, 1);
        MoveWindow(*vlab, 162, y, 48, 25, 1);
        MoveWindow(*vbox, 212, y - 3, 74, 130, 1);
        MoveWindow(*sec, 292, y - 3, (left - 386).max(130), 30, 1);
        MoveWindow(*minus, left - 84, y - 3, 30, 30, 1);
        MoveWindow(*plus, left - 50, y - 3, 30, 30, 1);
        MoveWindow(*edit, 20, y + 32, content, hs[i], 1);
    }
    MoveWindow(BUTTON, 20, (height - 48).max(0), 160, 34, 1);
    MoveWindow(
        UI_PREVIEW_HEADING,
        left + 12,
        14,
        (width - left - 82).max(1),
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
unsafe fn ui_select_all_from_edit(m: &Msg) -> bool {
    if m.message != 0x100 || m.wparam != 0x41 || GetKeyState(0x11) >= 0 || GetKeyState(0x12) < 0 {
        return false;
    }
    let h = m.hwnd;
    let mut is_edit = h == EDIT || h == TOP_EDIT || h == FOOT_EDIT || h == PAD_EDIT || h == WIDTH_EDIT;
    if !is_edit {
        for i in 0..4 {
            if h == MARGIN_EDIT[i] {
                is_edit = true;
            }
        }
    }
    if !is_edit {
        return false;
    }
    SendMessageW(h, 0x00B1, 0, -1);
    true
}

#[link(name = "user32")]
extern "system" {
    fn GetSysColorBrush(index: i32) -> H;
    fn GetWindowRect(w: H, r: *mut Rect) -> i32;
    fn EnableWindow(w: H, enable: i32) -> i32;
    fn SetForegroundWindow(w: H) -> i32;
    fn GetDlgCtrlID(w: H) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn SetTextColor(dc: H, color: u32) -> u32;
}
#[link(name = "winspool")]
extern "system" {
    fn PrinterProperties(owner: H, printer: H) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        owner: H,
        op: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> H;
}
static mut ABOUT_HWND: H = null_mut();
static mut ABOUT_REGISTERED: bool = false;
unsafe fn open_url(url: &str) {
    let op = wide("open");
    let target = wide(url);
    ShellExecuteW(
        null_mut(),
        op.as_ptr(),
        target.as_ptr(),
        std::ptr::null(),
        std::ptr::null(),
        1,
    );
}
unsafe extern "system" fn about_proc(w: H, m: u32, a: usize, b: isize) -> isize {
    match m {
        0x111 => {
            let id = a & 0xffff;
            let code = (a >> 16) & 0xffff;
            if code == 0 {
                if id == 1 {
                    DestroyWindow(w);
                    return 0;
                }
                if id == 301 {
                    open_url(GITHUB_URL);
                    return 0;
                }
                if id == 302 {
                    open_url(DONATE_URL);
                    return 0;
                }
            }
            DefWindowProcW(w, m, a, b)
        }
        0x138 => {
            let dc = a as H;
            let child_h = b as H;
            SetBkMode(dc, 1);
            let id = GetDlgCtrlID(child_h);
            if id == 301 || id == 302 {
                SetTextColor(dc, 0x00CC6600);
            } else {
                SetTextColor(dc, 0);
            }
            GetSysColorBrush(5) as isize
        }
        0x10 => {
            DestroyWindow(w);
            0
        }
        2 => {
            ABOUT_HWND = null_mut();
            0
        }
        _ => DefWindowProcW(w, m, a, b),
    }
}
unsafe fn ui_about(owner: H) {
    let instance = GetModuleHandleW(null_mut());
    let class = wide("InstantLabelAbout");
    if !ABOUT_REGISTERED {
        let wc = WndClass {
            style: 3,
            proc_: Some(about_proc),
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: null_mut(),
            cursor: LoadCursorW(null_mut(), 32512 as *const u16),
            background: 6 as H,
            menu: null_mut(),
            class: class.as_ptr(),
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }
        ABOUT_REGISTERED = true;
    }
    let mut r = Rect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    GetWindowRect(owner, &mut r);
    let ww = 560;
    let wh = 380;
    let x = (r.left + r.right - ww) / 2;
    let y = (r.top + r.bottom - wh) / 2;
    EnableWindow(owner, 0);
    let h = CreateWindowExW(
        0,
        class.as_ptr(),
        wide("About Instant Label Printer").as_ptr(),
        0x80C80000,
        x,
        y,
        ww,
        wh,
        owner,
        null_mut(),
        instance,
        null_mut(),
    );
    if h.is_null() {
        EnableWindow(owner, 1);
        return;
    }
    ABOUT_HWND = h;
    let heading = child(h, "STATIC", "Instant Label Printer", 0, 0, instance);
    if !UI_HEADING_FONT.is_null() {
        SendMessageW(heading, 0x30, UI_HEADING_FONT as usize, 1);
    }
    let version = child(h, "STATIC", &format!("Version {}", APP_VERSION), 0, 0, instance);
    let author = child(h, "STATIC", &format!("Author: {}", APP_AUTHOR), 0, 0, instance);
    let year = child(h, "STATIC", &format!("© {} {}", APP_YEAR, APP_AUTHOR), 0, 0, instance);
    let desc = child(
        h,
        "STATIC",
        "Lightweight label and normal-printer app.\r\nZero bloat. No ads. No tracking. Does not require internet.",
        0,
        0,
        instance,
    );
    let github = child(
        h,
        "STATIC",
        "GitHub: https://github.com/designlook/Instant-Label-Printer-Rust",
        0x00000100,
        301,
        instance,
    );
    let donate = child(
        h,
        "STATIC",
        "Donate: https://buymeacoffee.com/3ubdnxapag",
        0x00000100,
        302,
        instance,
    );
    for link in [github, donate] {
        SendMessageW(link, 0x30, ui_link_font() as usize, 1);
    }
    let ok = child(h, "BUTTON", "OK", 0x00010001, 1, instance);
    MoveWindow(heading, 24, 16, 512, 30, 1);
    MoveWindow(version, 24, 54, 512, 22, 1);
    MoveWindow(author, 24, 76, 512, 22, 1);
    MoveWindow(year, 24, 98, 512, 22, 1);
    MoveWindow(desc, 24, 128, 512, 40, 1);
    MoveWindow(github, 24, 184, 512, 32, 1);
    MoveWindow(donate, 24, 222, 512, 32, 1);
    MoveWindow(ok, 224, 278, 112, 32, 1);
    ShowWindow(h, 5);
    UpdateWindow(h);
    SetFocus(ok);
    let mut msg: Msg = zeroed();
    while !ABOUT_HWND.is_null() {
        if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
            break;
        }
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    EnableWindow(owner, 1);
    SetForegroundWindow(owner);
}
unsafe fn ui_printer_properties(owner: H) {
    if PRINTER_NAME.is_empty() { message(owner, "No printer selected."); return; }
    let printer = PRINTER_NAME.clone();
    if std::process::Command::new("rundll32.exe")
        .args(["printui.dll,PrintUIEntry", "/p", "/n"])
        .arg(&printer)
        .spawn()
        .is_err()
    {
        message(owner, "Could not open printer properties.");
    }
}

