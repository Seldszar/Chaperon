#![windows_subsystem = "windows"]

use clap::Parser;
use which::which_in;
use std::ffi::OsStr;
use std::process::Command;
use std::time::{Duration, Instant};
use std::{env, thread};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Duration in milliseconds before the process watcher times out
    #[arg(short, long, default_value_t = 30000)]
    timeout: u64,

    /// Delay in milliseconds between process checks
    #[arg(short, long, default_value_t = 1000)]
    interval: u64,

    /// Optional process to wait for exit
    #[arg(short, long, value_name = "PROCESS_NAME")]
    wait: Option<String>,

    /// Additional processes to kill
    #[arg(short, long, value_name = "PROCESS_NAME")]
    kill: Vec<String>,

    /// Program to launch
    program: String,

    /// Additional program arguments
    arguments: Vec<String>,
}

fn main() -> Result<(), String> {
    let cli = Cli::parse();

    let program = which_in(&cli.program, env::var("PATH").ok(), env::current_dir().expect("current directory not found"))
        .map_err(|err| format!("Could not find program {}: {err}", cli.program))?;

    let mut child = Command::new(program).args(cli.arguments).spawn()
        .map_err(|err| format!("Could not start program {}: {err}", cli.program))?;

    let mut sys = System::new()
        .map_err(|err| err.to_string())?;

    if let Some(name) = cli.wait {
        println!("Program {} (ID: {}) spawned, waiting for process {}...", cli.program, child.id(), name);

        let deadline = Instant::now() + Duration::from_millis(cli.timeout);
        let poll = Duration::from_millis(cli.interval);

        let (pid, start_time) = loop {
            sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());

            if let Some(p) = sys.processes_by_name(OsStr::new(&name)).next() {
                break (p.pid(), p.start_time());
            }

            if Instant::now() >= deadline {
                return Err(format!("Process {} not found", name));
            }

            thread::sleep(poll);
        };

        println!("Process {} (ID: {}) found, waiting to exit...", pid, name);

        loop {
            sys.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, ProcessRefreshKind::nothing());

            if sys.process(pid).is_none_or(|p| p.start_time() > start_time) {
                break;
            }

            thread::sleep(poll);
        }

        println!("Killing program {} (ID: {})...", cli.program, child.id());
        child.kill().expect("process should be killed");
    }

    println!("Waiting program {} (ID: {}) to exit...", cli.program, child.id());
    child.wait().expect("child should be running");

    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());

    for name in cli.kill {
        println!("Killing process {}...", name);

        for process in sys.processes_by_name(OsStr::new(&name)) {
            process.kill();
        }
    }

    Ok(())
}
