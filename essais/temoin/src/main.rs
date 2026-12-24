#![windows_subsystem = "windows"]
//! Fenêtre vide : le minimum que Windows fait payer à tout programme.
use std::{mem::zeroed, ptr::{null, null_mut}};
use windows_sys::Win32::{System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::*};
fn main() { unsafe {
    let c: Vec<u16> = "CalcoWindow\0".encode_utf16().collect();
    let mut wc: WNDCLASSW = zeroed(); wc.lpfnWndProc = Some(DefWindowProcW); wc.hInstance = GetModuleHandleW(null()); wc.lpszClassName = c.as_ptr();
    RegisterClassW(&wc);
    CreateWindowExW(0, c.as_ptr(), c.as_ptr(), WS_POPUP | WS_VISIBLE, 300, 50, 340, 580, null_mut(), null_mut(), wc.hInstance, null());
    let mut m: MSG = zeroed();
    while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { if m.message == WM_CLOSE { break } DispatchMessageW(&m); }
} }
