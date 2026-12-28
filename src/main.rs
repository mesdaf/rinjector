use sysinfo::{System, Pid};

struct ProcessInfo {
    pid: Pid,
    name: String,
    exe: Option<String>,
    memory_usage: u64,
    cpu_usage: f32
}

fn get_all_process() -> Vec<ProcessInfo>{
    let mut process_list= Vec::new();

    let mut sys = System::new_all().expect("init sysinfo");;
    sys.refresh_all();

    for (pid, process) in sys.processes() {
        let f = ProcessInfo{
            pid: *pid,
            name: process.name().to_string_lossy().into_owned(),
            exe: process.exe().map(|e| e.to_string_lossy().into_owned()),
            memory_usage: process.memory(),
            cpu_usage: process.cpu_usage()
        };  

        process_list.push(f)
    }


    process_list
}  

fn print_processes(processes: &Vec<ProcessInfo>){
    for process_info in processes{
        println!("PÏD: {} | Process name: {} | memory_usage: {}", process_info.pid, process_info.name, process_info.memory_usage);
    }
}

fn main() {

    let process_list = get_all_process();
    print_processes(&process_list);

}
