#[link(name = "winspool")]
extern "system" {
    fn OpenPrinterW(name: *mut u16, printer: *mut H, defaults: *mut c_void) -> i32;
    fn ClosePrinter(printer: H) -> i32;
    fn DocumentPropertiesW(
        owner: H,
        printer: H,
        name: *mut u16,
        output: *mut c_void,
        input: *mut c_void,
        mode: u32,
    ) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateDCW(
        driver: *const u16,
        device: *const u16,
        output: *const u16,
        mode: *const c_void,
    ) -> H;
}
fn settings_path() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| {
        std::path::PathBuf::from(p)
            .join("DymoLabel")
            .join("settings.bin")
    })
}
unsafe fn print_direct(owner: H, preview: bool) {
    let n = GetWindowTextLengthW(EDIT);
    let mut text = vec![0u16; n.max(0) as usize + 1];
    let got = GetWindowTextW(EDIT, text.as_mut_ptr(), text.len() as i32);
    text.truncate(got.max(0) as usize);
    let uses = template_uses(cb_sel(SPLIT_BOX));
    let body_empty = String::from_utf16_lossy(&text).trim().is_empty();
    let has_text = (uses[1] && !body_empty)
        || (uses[0] && !field_string(TOP_EDIT).trim().is_empty())
        || (uses[2] && !field_string(FOOT_EDIT).trim().is_empty());
    if !has_text && cb_sel(DATE_BOX) <= 0 {
        message(owner, "Type a label first.");
        return;
    }
    if layout_values().is_none() { message(owner, "Padding must be 0 to 0.5 inches and border width 0.1 to 12 points."); return; }
    save_layout(); qr_save();
    let mut name = wide("DYMO LabelWriter 400 Turbo");
    let mut printer: H = null_mut();
    if OpenPrinterW(name.as_mut_ptr(), &mut printer, null_mut()) == 0 {
        message(
            owner,
            "Could not open the DYMO LabelWriter 400 Turbo queue.",
        );
        return;
    }
    let size = DocumentPropertiesW(owner, printer, name.as_mut_ptr(), null_mut(), null_mut(), 0);
    if size <= 0 || size > 1048576 {
        ClosePrinter(printer);
        message(owner, "Could not read DYMO printer settings.");
        return;
    }
    let len = size as usize;
    let mut mode = vec![0u32; (len + 3) / 4];
    if DocumentPropertiesW(
        owner,
        printer,
        name.as_mut_ptr(),
        mode.as_mut_ptr().cast(),
        null_mut(),
        2,
    ) != 1
    {
        ClosePrinter(printer);
        message(owner, "Could not load DYMO printer defaults.");
        return;
    }
    let path = settings_path();
    if let Some(bytes) = path
        .as_ref()
        .and_then(|p| std::fs::read(p).ok())
        .filter(|b| b.len() == len)
    {
        let mut old = vec![0u32; (len + 3) / 4];
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), old.as_mut_ptr().cast::<u8>(), len);
        if DocumentPropertiesW(
            owner,
            printer,
            name.as_mut_ptr(),
            mode.as_mut_ptr().cast(),
            old.as_mut_ptr().cast(),
            10,
        ) != 1
        {
            DocumentPropertiesW(
                owner,
                printer,
                name.as_mut_ptr(),
                mode.as_mut_ptr().cast(),
                null_mut(),
                2,
            );
        }
    }
    let mut input = mode.clone();
    if !apply_paper(&mut input, len) { ClosePrinter(printer); message(owner, "Choose a valid label size."); return; }
    let choice = DocumentPropertiesW(owner, printer, name.as_mut_ptr(), mode.as_mut_ptr().cast(), input.as_mut_ptr().cast(), 10);
    ClosePrinter(printer);
    if choice != 1 { message(owner, "The DYMO driver rejected the selected size or orientation."); return; }
    let saved = path
        .as_ref()
        .map(|p| {
            p.parent()
                .map(|d| std::fs::create_dir_all(d).is_ok())
                .unwrap_or(false)
                && std::fs::write(
                    p,
                    std::slice::from_raw_parts(mode.as_ptr().cast::<u8>(), len),
                )
                .is_ok()
        })
        .unwrap_or(false);
    let driver = wide("WINSPOOL");
    let dc = CreateDCW(
        driver.as_ptr(),
        name.as_ptr(),
        std::ptr::null(),
        mode.as_ptr().cast(),
    );
    if dc.is_null() {
        message(owner, "Could not create a DYMO print context.");
        return;
    }
    let result = if preview { preview_label(owner, dc, &text) } else { render_label(dc, &text) };
    DeleteDC(dc);
    if !preview && result.is_ok() { record_label_print(); }
    match result {
        Ok(()) if preview => (), Ok(()) if saved => message(owner, "Job submitted to the Windows print queue."),
        Ok(()) => message(
            owner,
            "Job submitted, but settings could not be saved for next time.",
        ),
        Err(e) => message(owner, e),
    }
}




