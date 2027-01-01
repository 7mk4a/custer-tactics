//! Lets Windows read a line out loud. Made on first use; if there is no voice, the coach just stays quiet.
use core_logic::coach::spoken;
use std::{ffi::c_void, ptr::null_mut};
use windows_sys::{core::GUID, Win32::System::Com::*};
pub struct Voice(*mut c_void);
type This = *mut c_void;
impl Voice {
    pub fn new() -> Option<Voice> { unsafe {
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32); let mut p = null_mut();
        let (class, face) = (GUID::from_u128(0x96749377_3391_11d2_9ee3_00c04f797396), GUID::from_u128(0x6c44df74_72b9_4992_a1ec_ef996e0422d4));
        if CoCreateInstance(&class, null_mut(), CLSCTX_ALL, &face, &mut p) < 0 || p.is_null() { return None; } let v = Voice(p); let f: unsafe extern "system" fn(This, i32) -> i32 = std::mem::transmute(v.slot(28)); f(p, 1); Some(v)
    } }
    /// A function of ISpVoice by its place in the table (see sapi.h).
    unsafe fn slot(&self, i: usize) -> *const c_void { *(*(self.0 as *const *const *const c_void)).add(i) }
    /// Starts a line and returns at once. A new line cuts off the old one.
    pub fn say(&self, s: &str) -> bool { unsafe { let w: Vec<u16> = if s.is_empty() { vec![0] } else { spoken(s).encode_utf16().chain([0]).collect() }; let f: unsafe extern "system" fn(This, *const u16, u32, *mut u32) -> i32 = std::mem::transmute(self.slot(20)); f(self.0, w.as_ptr(), 1 | 2 | 8, null_mut()) >= 0 } }
    pub fn done(&self) -> bool { unsafe { let f: unsafe extern "system" fn(This, u32) -> i32 = std::mem::transmute(self.slot(32)); f(self.0, 0) != 1 } }
    pub fn hold(&self, on: bool) { unsafe { let f: unsafe extern "system" fn(This) -> i32 = std::mem::transmute(self.slot(if on { 16 } else { 17 })); f(self.0); } }
}
