use sysinfo::{Pid, System};

use windows::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::Threading::{OpenProcess, PROCESS_ACCESS_RIGHTS},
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

    pub fn open(pid: u32, access: PROCESS_ACCESS_RIGHTS) -> Result<Self, windows::core::Error> {
        let handle = unsafe { OpenProcess(access, false, pid)? };

        Ok(Self { handle })
    }
}

#[derive(Debug, Clone, PartialEq)]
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

pub fn get_all_process_name() -> Vec<String> {
    let mut all_processes_name: Vec<String> = Vec::new();

    let all_processes = get_all_process();

    for process in all_processes {
        all_processes_name.push(process.name);
    }

    all_processes_name
}
