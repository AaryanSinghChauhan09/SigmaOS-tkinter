//! sigmaos-tkinter — SigmaOS Tkinter Python GUI toolkit integration CLI
#![forbid(unsafe_code)]

use std::env;
use std::path::PathBuf;
use std::process::exit;
use std::process::Command;

const TOOLS: &[&str] = &["python3"];
const IMPORTS: &[&str] = &["tkinter"];

fn find_on_path(name: &str) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;
    for dir in env::split_paths(&paths) {
        let c = dir.join(name);
        if c.is_file() {
            return Some(c);
        }
    }
    None
}

fn check_import(module: &str) -> bool {
    Command::new("python3")
        .args(["-c", &format!("import {}", module)])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn detect() -> sigmaos_tkinter::TkinterRuntime {
    let mut rt = sigmaos_tkinter::TkinterRuntime::default();
    rt.runtime_present = TOOLS.iter().any(|t| find_on_path(t).is_some());
    rt.bindings = IMPORTS
        .iter()
        .filter(|m| check_import(m))
        .map(|m| m.to_string())
        .collect();
    rt
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-tkinter <command> [args]");
    eprintln!("commands:");
    eprintln!("  info                        runtime/binding detection");
    eprintln!("  env                         environment exports");
    eprintln!("  run <script.py> [args...]   run a script with the runtime");
    eprintln!("  check <module>              check a Python module import");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let rt = detect();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "info" => {
                println!("runtime: {}", if rt.runtime_present { "yes" } else { "no" });
                println!(
                    "bindings: {}",
                    if rt.bindings.is_empty() {
                        "none".into()
                    } else {
                        rt.bindings.join(", ")
                    }
                );
                println!(
                    "status: {}",
                    if rt.is_usable() {
                        "usable"
                    } else {
                        "not usable"
                    }
                );
            }
            "env" => {
                let out = rt.render_env();
                println!("{}", if out.is_empty() { "(none)".into() } else { out });
            }
            "run" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-tkinter run <script.py> [args...]".into());
                }
                let status = Command::new("python3")
                    .arg(&args[1])
                    .args(&args[2..])
                    .status()
                    .map_err(|e| format!("cannot run python3: {e}"))?;
                if !status.success() {
                    return Err(format!("script exited with {status}"));
                }
            }
            "check" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-tkinter check <module>".into());
                }
                let ok = check_import(&args[1]);
                println!("{}", if ok { "yes" } else { "no" });
                if !ok {
                    exit(1);
                }
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-tkinter: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
