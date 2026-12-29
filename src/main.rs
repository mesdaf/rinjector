mod process;
mod loader;

use core::ffi::c_void;
use windows::Win32::System::Diagnostics::Debug::WriteProcessMemory;
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use windows::Win32::System::Threading::CreateRemoteThread;
use windows::Win32::{
    Foundation::{HANDLE},
    System::{
        Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAllocEx},
    },
};
use windows::core::s;

use process::{ProcessHandle, ProcessInfo};


fn print_processes(processes: &Vec<ProcessInfo>) {
    for process_info in processes {
        println!(
            "PID: {} | Process name: {} | memory_usage: {}",
            process_info.pid, process_info.name, process_info.memory_usage
        );
    }
}

fn virtually_allocate(handle: HANDLE, size: usize) -> *mut c_void {
    unsafe {
        let ptr = VirtualAllocEx(handle, None, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        assert!(!ptr.is_null(), "VirtualAllocEx failed");
        return ptr;
    }
}

fn main() {
    let process_list = process::get_all_process();
    print_processes(&process_list);

    // tests
    let process_handle = match ProcessHandle::open_process_for_injection(17732) {
        Ok(handle) => handle,
        Err(err) => {
            eprintln!("failed to open process: {err}");
            return;
        }
    };

    unsafe {
        let h_k32 = GetModuleHandleA(s!("kernel32.dll")).unwrap();
        let load_lib = GetProcAddress(h_k32, s!("LoadLibraryA")).unwrap();

        // debug test
        let dll_path = r"C:\Users\bhop\Documents\DEV\MESDAF\dll_test\target\release\coucou.dll";

        let size = (dll_path.encode_utf16().count() + 1) * 2;

        let remote_buf = virtually_allocate(process_handle.raw_handle(), size);
        WriteProcessMemory(
            process_handle.raw_handle(),
            remote_buf,
            dll_path.as_ptr() as *const _,
            dll_path.len(),
            None,
        )
        .unwrap();

        let fn_ptr: extern "system" fn(*mut core::ffi::c_void) -> u32 =
            std::mem::transmute(load_lib);
        CreateRemoteThread(
            process_handle.raw_handle(),
            None,
            0,
            Some(fn_ptr),
            Some(remote_buf),
            0,
            None,
        )
        .unwrap();
    }
}
