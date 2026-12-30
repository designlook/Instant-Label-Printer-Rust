#[link(name = "gdi32")]
extern "system" {
    fn CreatePen(style: i32, width: i32, color: u32) -> H;
    fn Rectangle(dc: H, left: i32, top: i32, right: i32, bottom: i32) -> i32;
}
unsafe fn render_label(dc: H, body: &[u16]) -> Result<(), &'static str> {
    let metrics = (
        GetDeviceCaps(dc, 8),
        GetDeviceCaps(dc, 10),
        GetDeviceCaps(dc, 88),
        GetDeviceCaps(dc, 90),
    );
    draw_label(dc, body, metrics, true)
}
unsafe fn measure_section_text(dc: H, lf: &LogFont, text: &[u16], aw: i32, format: u32) -> Option<(i32, i32)> {
    let f = CreateFontIndirectW(lf);
    if f.is_null() {
        return None;
    }
    let prev = SelectObject(dc, f);
    if prev.is_null() || prev as isize == -1 {
        DeleteObject(f);
        return None;
    }
    let mut r = Rect {
        left: 0,
        top: 0,
        right: aw,
        bottom: 0,
    };
    let h = DrawTextW(
        dc,
        text.as_ptr(),
        text.len() as i32,
        &mut r,
        format | 0x400,
    );
    let tw = r.right - r.left;
    SelectObject(dc, prev);
    DeleteObject(f);
    if h > 0 {
        Some((tw, h))
    } else {
        None
    }
}
unsafe fn section_text_fits(
    dc: H,
    i: usize,
    text: &[u16],
    aw: i32,
    avail_h: i32,
    py: i32,
    format: u32,
    dy: i32,
    pt: i32,
) -> bool {
    let mut lf = SEC_FONT[i];
    lf.height = -((pt * dy + 360) / 720).max(1);
    lf.width = 0;
    match measure_section_text(dc, &lf, text, aw, format) {
        Some((tw, h)) => tw <= aw && h + 2 * py <= avail_h,
        None => false,
    }
}
unsafe fn fit_section_font(
    dc: H,
    i: usize,
    text: &[u16],
    aw: i32,
    avail_h: i32,
    py: i32,
    format: u32,
    dy: i32,
) -> Result<i32, &'static str> {
    let max_pt = SEC_PT[i];
    if section_text_fits(dc, i, text, aw, avail_h, py, format, dy, max_pt) {
        return Ok(max_pt);
    }
    let min_pt = 60;
    if !section_text_fits(dc, i, text, aw, avail_h, py, format, dy, min_pt) {
        return Err("Text does not fit its section even at the smallest font size. Reduce the text or padding, or choose a different split.");
    }
    let mut lo = min_pt;
    let mut hi = max_pt - 1;
    let mut best = min_pt;
    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        if section_text_fits(dc, i, text, aw, avail_h, py, format, dy, mid) {
            best = mid;
            lo = mid + 1;
        } else {
            hi = mid - 1;
        }
    }
    Ok(best)
}
unsafe fn draw_label(
    dc: H,
    body: &[u16],
    metrics: (i32, i32, i32, i32),
    printing: bool,
) -> Result<(), &'static str> {
    let (width, height, dx, dy) = metrics;
    if width <= 0 || height <= 0 || dx <= 0 || dy <= 0 {
        return Err("The printer did not report a usable label area.");
    }
    let (border, padding, thickness) = layout_values()
        .ok_or("Padding must be 0 to 0.5 inches and border width 0.1 to 12 points.")?;
    let uses = template_uses(cb_sel(SPLIT_BOX));
    let mut texts = [field_text(TOP_EDIT), body.to_vec(), field_text(FOOT_EDIT)];
    for i in 0..3 {
        if !uses[i] {
            texts[i].clear();
        }
    }
    let mut qrs: [Option<QrCode>; 3] = [None, None, None];
    for i in 0..3 {
        let text = String::from_utf16_lossy(&texts[i]);
        if qr_enabled(i) && !text.trim().is_empty() {
            qrs[i] = Some(qr_encode(text.trim())?);
        }
    }
    let (cuts, den) = match cb_sel(SPLIT_BOX) {
        0 => ([0, 1, 2, 3], 3),
        1 => ([0, 1, 3, 4], 4),
        2 => ([0, 1, 4, 5], 5),
        3 => ([0, 2, 3, 4], 4),
        4 => ([0, 1, 2, 4], 4),
        5 => ([0, 0, 1, 1], 1),
        6 => ([0, 1, 1, 2], 2),
        7 => ([0, 1, 1, 3], 3),
        8 => ([0, 2, 2, 3], 3),
        _ => ([0, 1, 3, 4], 4),
    };
    let date_pos = cb_sel(DATE_BOX).clamp(0, 6);
    let date = if date_pos > 0 {
        today_text()
    } else {
        Vec::new()
    };
    let mx = (dx / 28).max(1);
    let my = (dy / 28).max(1);
    let margin = margin_values().ok_or("Page margins must be numbers from 0 to 5 inches.")?;
    let left_edge = mx + (margin[2] * dx as f64).round() as i32;
    let right_edge = width - mx - (margin[3] * dx as f64).round() as i32;
    let top_edge = my + (margin[0] * dy as f64).round() as i32;
    let bottom_edge = height - my - (margin[1] * dy as f64).round() as i32;
    if left_edge >= right_edge || top_edge >= bottom_edge {
        return Err("Page margins leave no printable area.");
    }
    let penw = if border {
        ((thickness * dy as f64 / 72.0).round() as i32).max(1)
    } else {
        0
    };
    let px = if border {
        (padding * dx as f64).round() as i32 + penw
    } else {
        0
    };
    let py = if border {
        (padding * dy as f64).round() as i32 + penw
    } else {
        0
    };
    let left = left_edge + px;
    let right = right_edge - px;
    let aw = right - left;
    if aw <= 0 {
        return Err("The border or padding leaves no printable space.");
    }
    let format = 0x10 | 0x800 | 0x2000 | alignment_flags();
    let ah = bottom_edge - top_edge;
    if ah <= 0 {
        return Err("Page margins leave no printable area.");
    }
    let mut fitted_pt = [SEC_PT[0], SEC_PT[1], SEC_PT[2]];
    for i in 0..3 {
        if qrs[i].is_some() || String::from_utf16_lossy(&texts[i]).trim().is_empty() {
            continue;
        }
        let y1 = top_edge + ah * cuts[i] / den;
        let y2 = top_edge + ah * cuts[i + 1] / den;
        fitted_pt[i] = fit_section_font(dc, i, &texts[i], aw, y2 - y1, py, format, dy)?;
    }
    let mut fonts: [H; 4] = [null_mut(); 4];
    for i in 0..3 {
        let mut lf = SEC_FONT[i];
        lf.height = -((fitted_pt[i] * dy + 360) / 720).max(1);
        lf.width = 0;
        fonts[i] = CreateFontIndirectW(&lf);
        if fonts[i].is_null() {
            for f in fonts {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
            return Err("Could not create a section font.");
        }
    }
    if date_pos > 0 {
        let mut lf = FONT;
        lf.face = [0; 32];
        for (i, c) in "Segoe UI".encode_utf16().enumerate() {
            lf.face[i] = c;
        }
        lf.height = -((10 * dy + 48) / 96).max(1);
        lf.width = 0;
        lf.weight = 700;
        lf.italic = 0;
        lf.underline = 0;
        lf.strikeout = 0;
        fonts[3] = CreateFontIndirectW(&lf);
        if fonts[3].is_null() {
            for f in fonts {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
            return Err("Could not create the date font.");
        }
    }
    let old = SelectObject(dc, fonts[0]);
    if old.is_null() || old as isize == -1 {
        for f in fonts {
            if !f.is_null() {
                DeleteObject(f);
            }
        }
        return Err("Could not select a font.");
    }
    let result = (|| -> Result<(), &'static str> {
        let mut date_box = (0, 0, 0, 0);
        if date_pos > 0 {
            let prev = SelectObject(dc, fonts[3]);
            if prev.is_null() || prev as isize == -1 {
                return Err("Could not select the date font.");
            }
            let mut r = Rect {
                left: 0,
                top: 0,
                right: right_edge - left_edge,
                bottom: 0,
            };
            let dh = DrawTextW(
                dc,
                date.as_ptr(),
                date.len() as i32,
                &mut r,
                0x20 | 0x800 | 0x400,
            );
            let dw = r.right - r.left;
            if dh <= 0 || dw > right_edge - left_edge || dh > bottom_edge - top_edge {
                return Err("The date does not fit this label.");
            }
            let x = match date_pos {
                1 | 6 => left_edge,
                2 | 5 => (left_edge + right_edge - dw) / 2,
                _ => right_edge - dw,
            };
            let y = if date_pos <= 3 {
                top_edge
            } else {
                bottom_edge - dh
            };
            date_box = (x, y, dw, dh);
        }
        let mut boxes = [(0i32, 0i32, 0i32, 0i32); 3];
        for i in 0..3 {
            if String::from_utf16_lossy(&texts[i]).trim().is_empty() {
                continue;
            }
            let y1 = top_edge + ah * cuts[i] / den;
            let y2 = top_edge + ah * cuts[i + 1] / den;
            if let Some(qr) = &qrs[i] {
                let total = qr.size as i32 + 8;
                let side = aw.min(y2 - y1 - 2 * py);
                let module = if side > 0 { side / total } else { 0 };
                if module < 1 {
                    return Err("QR code does not fit its section. Use a larger section, less padding, or a different split.");
                }
                let drawn = module * total;
                let y = match i {
                    0 => y1 + py,
                    1 => y1 + (y2 - y1 - drawn) / 2,
                    _ => y2 - py - drawn,
                };
                let x = match ALIGNMENT {
                    0 => left,
                    2 => right - drawn,
                    _ => left + (aw - drawn) / 2,
                };
                boxes[i] = (x, y, drawn, drawn);
                continue;
            }
            let prev = SelectObject(dc, fonts[i]);
            if prev.is_null() || prev as isize == -1 {
                return Err("Could not select a section font.");
            }
            let mut r = Rect {
                left: 0,
                top: 0,
                right: aw,
                bottom: 0,
            };
            let h = DrawTextW(
                dc,
                texts[i].as_ptr(),
                texts[i].len() as i32,
                &mut r,
                format | 0x400,
            );
            let tw = r.right - r.left;
            if h <= 0 || tw > aw || h + 2 * py > y2 - y1 {
                return Err("Text does not fit its section. Use a smaller font, less text, less padding, or a different split.");
            }
            let y = match i {
                0 => y1 + py,
                1 => y1 + (y2 - y1 - h) / 2,
                _ => y2 - py - h,
            };
            let x = match ALIGNMENT {
                0 => left,
                2 => right - tw,
                _ => left + (aw - tw) / 2,
            };
            boxes[i] = (x, y, tw, h);
        }
        if date_pos > 0 {
            let (x, y, w, h) = date_box;
            let gx = (dx / 96).max(1);
            let gy = (dy / 96).max(1);
            for (bx, by, bw, bh) in boxes {
                if bh > 0
                    && bx - px < x + w + gx
                    && bx + bw + px > x - gx
                    && by - py < y + h + gy
                    && by + bh + py > y - gy
                {
                    return Err(
                        "Date overlaps a section. Move the date or adjust text or alignment.",
                    );
                }
            }
        }
        SetBkMode(dc, 1);
        if printing {
            let title = wide("Dymo Label");
            let doc = DocInfo {
                size: std::mem::size_of::<DocInfo>() as i32,
                name: title.as_ptr(),
                output: null(),
                datatype: null(),
                flags: 0,
            };
            if StartDocW(dc, &doc) <= 0 {
                return Err("Could not start the print job.");
            }
            if StartPage(dc) <= 0 {
                AbortDoc(dc);
                return Err("Could not start the label page.");
            }
        }
        let pen = if border {
            CreatePen(0, penw, 0)
        } else {
            null_mut()
        };
        if border && pen.is_null() {
            if printing {
                AbortDoc(dc);
            }
            return Err("Could not create the border.");
        }
        let oldpen = if border {
            SelectObject(dc, pen)
        } else {
            null_mut()
        };
        let oldbrush = if border {
            SelectObject(dc, GetStockObject(5))
        } else {
            null_mut()
        };
        let mut ok = true;
        for i in 0..3 {
            let (x, y, tw, h) = boxes[i];
            if h == 0 {
                continue;
            }
            SelectObject(dc, fonts[i]);
            if border
                && Rectangle(
                    dc,
                    x - px + penw,
                    y - py + penw,
                    x + tw + px - penw,
                    y + h + py - penw,
                ) == 0
            {
                ok = false;
            }
            if let Some(qr) = &qrs[i] {
                let total = qr.size as i32 + 8;
                let module = tw / total;
                let ox = x + 4 * module;
                let oy = y + 4 * module;
                let brush = GetStockObject(4);
                for row in 0..qr.size {
                    let mut col = 0;
                    while col < qr.size {
                        if qr.modules[row * qr.size + col] {
                            let start = col;
                            while col < qr.size && qr.modules[row * qr.size + col] {
                                col += 1;
                            }
                            let ry = oy + row as i32 * module;
                            let r = Rect {
                                left: ox + start as i32 * module,
                                top: ry,
                                right: ox + col as i32 * module,
                                bottom: ry + module,
                            };
                            if FillRect(dc, &r, brush) == 0 {
                                ok = false;
                            }
                        } else {
                            col += 1;
                        }
                    }
                }
            } else {
                let mut r = Rect {
                    left,
                    top: y,
                    right,
                    bottom: y + h,
                };
                if DrawTextW(dc, texts[i].as_ptr(), texts[i].len() as i32, &mut r, format) <= 0 {
                    ok = false;
                }
            }
        }
        if border {
            SelectObject(dc, oldbrush);
            SelectObject(dc, oldpen);
            DeleteObject(pen);
        }
        if date_pos > 0 {
            SelectObject(dc, fonts[3]);
            let (x, y, dw, dh) = date_box;
            let mut r = Rect {
                left: x,
                top: y,
                right: x + dw,
                bottom: y + dh,
            };
            if DrawTextW(dc, date.as_ptr(), date.len() as i32, &mut r, 0x20 | 0x800) <= 0 {
                ok = false;
            }
        }
        if printing {
            if ok && EndPage(dc) > 0 && EndDoc(dc) > 0 {
                Ok(())
            } else {
                AbortDoc(dc);
                Err("The print job could not be submitted. Check the printer and its queue.")
            }
        } else if ok {
            Ok(())
        } else {
            Err("Could not draw the preview.")
        }
    })();
    SelectObject(dc, old);
    for f in fonts {
        if !f.is_null() {
            DeleteObject(f);
        }
    }
    result
}

