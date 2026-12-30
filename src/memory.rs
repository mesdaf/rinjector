use windows::Win32::{
    Foundation::HANDLE,
    System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAllocEx},
};

use core::ffi::c_void;

use crate::loader::strategy::LoadError;

pub fn virtually_allocate(
    handle: HANDLE,
    size: usize,
) -> Result<*mut c_void, LoadError> {
    unsafe {
        let ptr = VirtualAllocEx(handle, None, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);

        if ptr.is_null() {
            return Err(LoadError::VirtualAlloc);
        }

        Ok(ptr)
    }
}
