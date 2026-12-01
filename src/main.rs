#![windows_subsystem = "windows"]

use clap::Parser;
use std::ffi::OsStr;
use std::process::Command;
use std::time::{Duration, Instant};
use std::{fs, thread};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Parser)]
#[command(about, long_about = None)]
struct Cli {
    /// Duration in milliseconds before the process watcher times out
    #[arg(short, long, default_value_t = 30000)]
    timeout: u64,

    /// Delay in milliseconds between process checks
    #[arg(short, long, default_value_t = 1000)]
    interval: u64,

    /// Name of the program to launch
    program_path: String,

    /// Name of the process to watch
    process_name: String,

    /// Additional program arguments
    arguments: Vec<String>,
}

fn main() -> Result<(), String> {
    let cli = Cli::parse();

    let program = fs::canonicalize(&cli.program_path)
        .map_err(|err| format!("Could not find {}: {err}", cli.program_path))?;

    let child = Command::new(&program).args(cli.arguments).spawn()
        .map_err(|err| format!("Could not start {}: {err}", cli.program_path))?;

    println!("Program {} (ID: {}) spawned, waiting for process {}...", cli.program_path, child.id(), cli.process_name);

    let name = OsStr::new(&cli.process_name);
    let deadline = Instant::now() + Duration::from_millis(cli.timeout);
    let poll = Duration::from_millis(cli.interval);

    let mut sys = System::new().map_err(|e| e.to_string())?;

    let (pid, start_time) = loop {
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());

        if let Some(p) = sys.processes_by_name(name).next() {
            break (p.pid(), p.start_time());
        }

        if Instant::now() >= deadline {
            return Err(format!("Process {} not found", cli.process_name));
        }

        thread::sleep(poll);
    };

    drop(sys);
    println!("Process {} (ID: {}) found, waiting to exit...", pid, cli.process_name);

    let mut sys = System::new().map_err(|e| e.to_string())?;

    loop {
        sys.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, ProcessRefreshKind::nothing());

        if sys.process(pid).is_none_or(|p| p.start_time() > start_time) {
            break;
        }

        thread::sleep(poll);
    }

    println!("Process {} (ID: {}) exitted, killing spawned process...", cli.process_name, pid);

    if let Some(program_name) = program.file_name() {
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());

        for process in sys.processes_by_name(program_name) {
            process.kill();
        }
   }

   Ok(())
}
