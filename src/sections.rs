static mut TOP_EDIT:H=null_mut(); static mut FOOT_EDIT:H=null_mut(); static mut TOP_LABEL:H=null_mut(); static mut BODY_LABEL:H=null_mut(); static mut FOOT_LABEL:H=null_mut();
static mut SPLIT_LABEL:H=null_mut(); static mut SPLIT_BOX:H=null_mut(); static mut BORDER_BOX:H=null_mut(); static mut PAD_LABEL:H=null_mut(); static mut PAD_EDIT:H=null_mut(); static mut WIDTH_LABEL:H=null_mut(); static mut WIDTH_EDIT:H=null_mut();
unsafe fn field_text(h:H)->Vec<u16> { let n=GetWindowTextLengthW(h).max(0) as usize; let mut b=vec![0u16;n+1]; let got=GetWindowTextW(h,b.as_mut_ptr(),b.len() as i32).max(0) as usize; b.truncate(got); b }
unsafe fn field_string(h:H)->String { String::from_utf16_lossy(&field_text(h)) }
fn layout_path()->Option<std::path::PathBuf> { settings_path().map(|p| p.with_file_name("layout.txt")) }
fn template_uses(split:i32)->[bool;3] { match split { 5=>[false,true,false], 6..=8=>[true,false,true], _=>[true,true,true] } }
unsafe fn create_sections(w:H,inst:H) {
    SPLIT_LABEL=child(w,"STATIC","Templates",0,0,inst); SPLIT_BOX=child(w,"COMBOBOX","",0x00210003,110,inst);
    for s in ["1/3 | 1/3 | 1/3","1/4 | 1/2 | 1/4","1/5 | 3/5 | 1/5","1/2 | 1/4 | 1/4","1/4 | 1/4 | 1/2","Single body (full label)","Top / footer: 1/2 | 1/2","Top / footer: 1/3 | 2/3","Top / footer: 2/3 | 1/3"] { cb_add(SPLIT_BOX,s); }
    BORDER_BOX=child(w,"BUTTON","Border around text",0x00010003,111,inst);
    PAD_LABEL=child(w,"STATIC","Padding (in)",0,0,inst); PAD_EDIT=child(w,"EDIT","0.10",0x00810080,112,inst);
    WIDTH_LABEL=child(w,"STATIC","Border (pt)",0,0,inst); WIDTH_EDIT=child(w,"EDIT","1",0x00810080,113,inst);
    TOP_LABEL=child(w,"STATIC","Top (top-aligned)",0,0,inst); BODY_LABEL=child(w,"STATIC","Body (centered)",0,0,inst); FOOT_LABEL=child(w,"STATIC","Footer (bottom-aligned)",0,0,inst);
    SEC_BUTTON[0]=child(w,"BUTTON","",0x00010000,116,inst); SEC_BUTTON[1]=child(w,"BUTTON","",0x00010000,117,inst); SEC_BUTTON[2]=child(w,"BUTTON","",0x00010000,118,inst); for i in 0..3 { update_sec_button(i); } let style=0x00800000|0x00200000|0x00010000|4|0x40|0x1000;
    TOP_EDIT=child(w,"EDIT","",style,114,inst); FOOT_EDIT=child(w,"EDIT","",style,115,inst); SendMessageW(TOP_EDIT,0xc5,4000,0); SendMessageW(FOOT_EDIT,0xc5,4000,0);
    let mut split=1usize; if let Some(s)=layout_path().and_then(|p| std::fs::read_to_string(p).ok()) { let v:Vec<_>=s.lines().collect(); if v.len()>=4 { split=v[0].parse::<usize>().ok().filter(|n| *n<9).unwrap_or(1); if v[1]=="1" { SendMessageW(BORDER_BOX,0xf1,1,0); } SetWindowTextW(PAD_EDIT,wide(v[2]).as_ptr()); SetWindowTextW(WIDTH_EDIT,wide(v[3]).as_ptr()); } } SendMessageW(SPLIT_BOX,0x14e,split,0);
}
unsafe fn layout_sections(width:i32,height:i32) {
    MoveWindow(SPLIT_LABEL,16,151,68,22,1); MoveWindow(SPLIT_BOX,88,145,290,200,1);
    MoveWindow(BORDER_BOX,16,184,170,24,1); MoveWindow(PAD_LABEL,196,188,85,20,1); MoveWindow(PAD_EDIT,284,183,65,25,1); MoveWindow(WIDTH_LABEL,364,188,80,20,1); MoveWindow(WIDTH_EDIT,448,183,65,25,1);
    let row=((height-274)/3).max(48); let y=222; let ww=(width-32).max(1);
    for (i,(label,edit)) in [(TOP_LABEL,TOP_EDIT),(BODY_LABEL,EDIT),(FOOT_LABEL,FOOT_EDIT)].iter().enumerate() { let yy=y+i as i32*row; MoveWindow(*label,16,yy,195,22,1); MoveWindow(SEC_BUTTON[i],220,yy-2,(width-236).max(1),25,1); MoveWindow(*edit,16,yy+26,ww,(row-32).max(20),1); }
}
unsafe fn layout_values()->Option<(bool,f64,f64)> { let on=SendMessageW(BORDER_BOX,0xf0,0,0)==1; let p=field_string(PAD_EDIT).trim().parse::<f64>().ok()?; let b=field_string(WIDTH_EDIT).trim().parse::<f64>().ok()?; if !p.is_finite()||!b.is_finite()||p<0.0||p>0.5||b<0.1||b>12.0 { return None; } Some((on,p,b)) }
unsafe fn save_layout() { if let Some(p)=layout_path() { let _=p.parent().map(std::fs::create_dir_all); let _=std::fs::write(p,format!("{}\n{}\n{}\n{}\n",cb_sel(SPLIT_BOX),if SendMessageW(BORDER_BOX,0xf0,0,0)==1 {1} else {0},field_string(PAD_EDIT),field_string(WIDTH_EDIT))); } }
#[link(name="user32")] extern "system" { fn SetWindowTextW(w:H,s:*const u16)->i32; }
use std::ptr::null;


