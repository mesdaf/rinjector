use sysinfo::{Pid, System};

use windows::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::{
        Threading::{
            OpenProcess, PROCESS_CREATE_THREAD, PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION,
            PROCESS_VM_READ, PROCESS_VM_WRITE,
        },
    },
};

pub struct ProcessHandle {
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

pub struct ProcessInfo {
    pub pid: Pid,
    pub name: String,
    pub exe: Option<String>,
    pub memory_usage: u64,
    pub cpu_usage: f32,
}

pub fn get_all_process() -> Vec<ProcessInfo> {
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
