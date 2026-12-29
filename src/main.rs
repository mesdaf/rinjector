use sysinfo::{Pid, System};

use windows::Win32::{
    Foundation::{CloseHandle, HANDLE}, System::{Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAllocEx}, Threading::{
        OpenProcess, PROCESS_CREATE_THREAD, PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE
    }}
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use windows::core::s;
use core::ffi::c_void;
use windows::Win32::System::Diagnostics::Debug::WriteProcessMemory;
use windows::Win32::System::Threading::CreateRemoteThread;




struct ProcessHandle {
    handle: HANDLE,
}
impl Drop for ProcessHandle {
    fn drop(&mut self) {
        let close_result = unsafe { CloseHandle(self.handle) };
        if let Err(err) = close_result {
            eprintln!("Failed to close handle: {err}");
        }
    }
}

impl ProcessHandle {
    pub fn raw_handle(&self) -> HANDLE {
        self.handle
    }

    pub fn open_process_for_injection(pid: u32) -> Result<ProcessHandle, windows::core::Error> {
        let handle: HANDLE = unsafe {
            OpenProcess(
                PROCESS_CREATE_THREAD
                    | PROCESS_QUERY_INFORMATION
                    | PROCESS_VM_OPERATION
                    | PROCESS_VM_WRITE
                    | PROCESS_VM_READ,
                false,
                pid,
            )?
        };

        println!("ok handle for {}", pid);
        Ok(ProcessHandle { handle })
    }
}

struct ProcessInfo {
    pid: Pid,
    name: String,
    exe: Option<String>,
    memory_usage: u64,
    cpu_usage: f32,
}

fn get_all_process() -> Vec<ProcessInfo> {
    let mut process_list = Vec::new();

    let mut sys = System::new_all().expect("init sysinfo");
    sys.refresh_all();

    for (pid, process) in sys.processes() {
        let process_info = ProcessInfo {
            pid: *pid,
            name: process.name().to_string_lossy().into_owned(),
            exe: process.exe().map(|e| e.to_string_lossy().into_owned()),
            memory_usage: process.memory(),
            cpu_usage: process.cpu_usage(),
        };

        process_list.push(process_info)
    }

    process_list
}

fn print_processes(processes: &Vec<ProcessInfo>) {
    for process_info in processes {
        println!(
            "PID: {} | Process name: {} | memory_usage: {}",
            process_info.pid, process_info.name, process_info.memory_usage
        );
    }
}

fn virtually_allocate(handle: HANDLE, size: usize) -> *mut c_void {
    unsafe{
        let ptr = VirtualAllocEx(handle, None, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        assert!(!ptr.is_null(), "VirtualAllocEx failed");
        return ptr
    }
}

fn main() {
    let process_list = get_all_process();
    print_processes(&process_list);

    // tests
    let process_handle = match ProcessHandle::open_process_for_injection(17732) {
        Ok(handle) => handle,
        Err(err) => {
            eprintln!("failed to open process: {err}");
            return;
        }
    };


    unsafe{
        let h_k32 = GetModuleHandleA(s!("kernel32.dll")).unwrap();
        let load_lib = GetProcAddress(h_k32, s!("LoadLibraryA")).unwrap();

        // debug test
        let dll_path = r"C:\Users\bhop\Documents\DEV\MESDAF\dll_test\target\release\coucou.dll";

        let size = (dll_path.encode_utf16().count() + 1) * 2;

        let remote_buf = virtually_allocate(
            process_handle.raw_handle(),
            size,
        );
        WriteProcessMemory(process_handle.raw_handle(), remote_buf, dll_path.as_ptr() as *const _, dll_path.len(), None).unwrap();


        let fn_ptr: extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(load_lib);
        CreateRemoteThread(process_handle.raw_handle(), None, 0, Some(fn_ptr), Some(remote_buf), 0, None).unwrap();
    }



}
