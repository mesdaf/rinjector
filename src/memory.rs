use windows::Win32::{
    Foundation::HANDLE,
    System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAllocEx},
};

use core::ffi::c_void;

pub fn virtually_allocate(handle: HANDLE, size: usize) -> *mut c_void {
    unsafe {
        let ptr = VirtualAllocEx(handle, None, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        assert!(!ptr.is_null(), "VirtualAllocEx failed"); // à changer en result 
        return ptr;
    }
}
