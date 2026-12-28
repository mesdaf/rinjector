use sysinfo::{Pid, System};

use windows::Win32::{Foundation::{CloseHandle, HANDLE}, System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION}};

struct ProcessHandle{
    handle: HANDLE
}
impl Drop for ProcessHandle{
    fn drop(&mut self){
        let close_result = unsafe { CloseHandle(self.handle) };
        if let Err(err) = close_result {
            eprintln!("Failed to close handle: {err}");
        }
    }
}

impl ProcessHandle{
    pub fn open_process_handle_by_pid(pid: u32) -> Result<ProcessHandle, windows::core::Error> {
        let handle = unsafe {
            OpenProcess(PROCESS_QUERY_INFORMATION, false, pid)?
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

fn main() {
    let process_list = get_all_process();
    print_processes(&process_list);

    // test
    let process_handle = ProcessHandle::open_process_handle_by_pid(18888);
}
