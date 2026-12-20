#![no_std]
#![allow(non_upper_case_globals)]
extern "C" {
    fn main(argc: i32, argv: *mut *mut u8) -> i32;
    fn ExitProcess(code: u32) -> !;
}
#[no_mangle]
pub unsafe extern "C" fn mainCRTStartup() -> ! {
    let code = main(0, core::ptr::null_mut());
    ExitProcess(code as u32)
}
#[no_mangle]
pub static mut _tls_index: u32 = 0;
#[export_name = "??_7type_info@@6B@"]
pub static mut TYPE_INFO_VFTABLE: [usize; 2] = [0, 0];

#[link_section = ".tls$"]
#[no_mangle]
pub static _tls_start: u8 = 0;
#[link_section = ".tls$Z"]
#[no_mangle]
pub static _tls_end: u8 = 0;

#[repr(C)]
pub struct TlsDirectory {
    start: *const u8,
    end: *const u8,
    index: *const u32,
    callbacks: *const usize,
    zero_fill: u32,
    characteristics: u32,
}
unsafe impl Sync for TlsDirectory {}
#[link_section = ".rdata$_tls_used"]
#[no_mangle]
pub static _tls_used: TlsDirectory = TlsDirectory {
    start: &_tls_start as *const u8,
    end: &_tls_end as *const u8,
    index: &raw const _tls_index as *const u32,
    callbacks: core::ptr::null(),
    zero_fill: 0,
    characteristics: 0x400000,
};
