//! Files in the calculator's archive, read where they lie.
use ferrisce::appvar;

extern "C" {
    fn ti_Open(name: *const u8, mode: *const u8) -> u8;
    fn ti_Close(handle: u8) -> isize;
    fn ti_GetSize(handle: u8) -> u16;
    fn ti_GetDataPtr(handle: u8) -> *const u8;
}
/// The contents of an AppVar, or None if it isn't there or is in RAM, where it could move.
pub fn file(name: &str) -> Option<&'static [u8]> {
    let mut n = [0u8; 9];
    n.get_mut(..name.len().min(8))?.copy_from_slice(name.as_bytes().get(..name.len().min(8))?);
    // SAFETY: the name is NUL-terminated and the slice is exactly the variable. Archived data stays put until something is
    // archived or deleted, which nothing in this program does while it holds one of these.
    unsafe {
        let h = ti_Open(n.as_ptr(), b"r\0".as_ptr());
        if h == 0 { return None; }
        let (p, len) = (ti_GetDataPtr(h), ti_GetSize(h) as usize);
        ti_Close(h);
        (!p.is_null() && (p as usize) < 0xD00000).then(|| core::slice::from_raw_parts(p, len))
    }
}

/// A copy of an AppVar, wherever it is.
#[allow(dead_code)]
pub fn read(name: &str) -> Option<alloc::vec::Vec<u8>> {
    let mut b = alloc::vec![0; appvar::len(name).ok()?];
    (appvar::read(name, &mut b).ok()? == b.len()).then_some(b)
}
/// Replaces an AppVar and puts it in the archive, where a crash can't reach it. Slices from `file` are no good afterwards.
#[allow(dead_code)]
pub fn write(name: &str, b: &[u8]) -> bool { appvar::replace(name, b).is_ok() && { let _ = appvar::set_archived(name, true); true } }
