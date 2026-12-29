use crate::memory::virtually_allocate;
use crate::process::ProcessHandle;

use super::strategy::{LoadError, LoadRequest, Loader};

use windows::Win32::System::Diagnostics::Debug::WriteProcessMemory;
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use windows::Win32::System::Threading::CreateRemoteThread;
use windows::Win32::System::Threading::{
    PROCESS_CREATE_THREAD, PROCESS_VM_OPERATION, PROCESS_VM_WRITE,
};

use windows::core::s;

pub struct NaiveLoadLibrary;

impl Loader for NaiveLoadLibrary {
    fn load(&self, request: &LoadRequest) -> Result<(), LoadError> {
        eprintln!("[DEBUG] ProcessHandle::open trying");

        let pid = request.pid;
        let handle = ProcessHandle::open(
            pid,
            PROCESS_CREATE_THREAD | PROCESS_VM_OPERATION | PROCESS_VM_WRITE,
        )?;

        unsafe {
            let h_k32 = GetModuleHandleA(s!("kernel32.dll")).unwrap();
            let load_lib = GetProcAddress(h_k32, s!("LoadLibraryA")).unwrap();

            let dll_path = request
                .library_path
                .to_str()
                .ok_or(LoadError::InvalidPathEncoding)?;
            let size = (dll_path.encode_utf16().count() + 1) * 2;

            let remote_buf = virtually_allocate(handle.raw_handle(), size);
            match WriteProcessMemory(
                handle.raw_handle(),
                remote_buf,
                dll_path.as_ptr() as *const _,
                dll_path.len(),
                None,
            ) {
                Ok(_) => println!("WriteProcessMemory: OK"),
                Err(err) => {
                    eprintln!("WriteProcessMemory failed: {err:#?}");
                    return Err(LoadError::Windows(err));
                }
            }

            let fn_ptr: extern "system" fn(*mut core::ffi::c_void) -> u32 =
                std::mem::transmute(load_lib);
            CreateRemoteThread(
                handle.raw_handle(),
                None,
                0,
                Some(fn_ptr),
                Some(remote_buf),
                0,
                None,
            )?;
        }
        Ok(())
    }
}
