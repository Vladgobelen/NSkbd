mod config;
mod constants;
mod kbd_socket;
mod keymap;
mod layout_notification;
mod modifier;
mod spell_checker;
mod switcher;
mod uinput;
mod xkeyboard;

use anyhow::{Context, Result};
use log::error;
use std::path::PathBuf;

use crate::switcher::KeyboardLayoutSwitcher;

fn main() -> Result<()> {
    std::panic::set_hook(Box::new(|panic_info| {
        use std::io::Write;
        let location = panic_info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()));
        let message = if let Some(s) = panic_info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = panic_info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Unknown panic".to_string()
        };

        let panic_msg = format!("PANIC at {:?}: {}", location, message);
        eprintln!("{}", panic_msg);
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("kbd_switcher.log")
        {
            let _ = writeln!(file, "{}", panic_msg);
            let _ = file.flush();
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }));

    match run_app() {
        Ok(()) => Ok(()),
        Err(e) => {
            error!("Application error: {}", e);
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

fn run_app() -> Result<()> {
    let config_dir = if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        PathBuf::from(xdg)
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".config")
    } else {
        PathBuf::from(".")
    }
    .join("nskbd");

    std::fs::create_dir_all(&config_dir).context("Failed to create config directory")?;

    let config_path = config_dir.join("config.json");
    let log_path = config_dir.join("kbd_switcher.log");

    let mut switcher = KeyboardLayoutSwitcher::new(
        config_path.to_str().unwrap_or("config.json"),
        log_path.to_str().unwrap_or("kbd_switcher.log"),
    )?;

    if std::env::args().any(|arg| arg == "--add") {
        switcher.add_current_window()?;
    } else {
        switcher.run()?;
    }
    Ok(())
}