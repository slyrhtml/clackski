mod audio;
mod config;
mod dock;
mod engine;
mod glass;
mod gui;
mod keyboard;
mod keys;
mod login;
mod menu;
mod sounds;
mod tray;
mod update;
mod widgets;

use engine::Engine;
use std::{fs::File, process::ExitCode, thread, time::Duration};

const HELP: &str = "\
clackski: mechanical keyboard sounds for your Mac

  clackski                     open the app (settings window + menu bar)
  clackski --hidden            start with the window closed
  clackski run                 run in this terminal with no window
  clackski list                list the switches
  clackski preview [switch]    hear a switch
  clackski get                 show the current settings
  clackski set <name> <value>  change a setting (applies to a running app)
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        [] => app(false),
        ["--hidden"] => app(true),
        ["run"] => headless(),
        ["list"] => list(),
        ["preview"] => preview(None),
        ["preview", switch] => preview(Some(switch)),
        ["get"] => {
            print!("{}", config::load().to_toml());
            println!("# {}", config::path().display());
            Ok(())
        }
        ["set", name, value] => set(name, value),
        ["help" | "-h" | "--help"] => {
            print!("{HELP}");
            Ok(())
        }
        _ => Err(format!("unrecognised command\n\n{HELP}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("clackski: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Two copies running would play every key twice.
fn single_instance() -> Result<File, String> {
    std::fs::create_dir_all(config::data_dir()).map_err(|e| e.to_string())?;
    let file = File::create(config::data_dir().join("lock")).map_err(|e| e.to_string())?;
    file.try_lock()
        .map_err(|_| "already running (look for the keycap icon in the menu bar)".to_string())?;
    Ok(file)
}

fn start_engine() -> std::sync::Arc<Engine> {
    let engine = Engine::new(config::load());
    engine.watch_config();
    let listener = engine.clone();
    keyboard::listen(move |event| listener.handle(event));
    engine
}

fn app(hidden: bool) -> Result<(), String> {
    let _lock = single_instance()?;
    gui::run(start_engine(), hidden).map_err(|e| e.to_string())
}

fn headless() -> Result<(), String> {
    let _lock = single_instance()?;
    let _engine = start_engine();
    println!("clackski running. Press Ctrl+C to stop.");
    loop {
        thread::sleep(Duration::from_secs(3600));
    }
}

fn list() -> Result<(), String> {
    let current = config::load().switch;
    for info in sounds::list() {
        let mark = if info.id == current { '*' } else { ' ' };
        println!(
            "{mark} {:<12} {} ({})",
            info.id,
            info.name,
            info.feel.label()
        );
    }
    Ok(())
}

fn preview(switch: Option<&str>) -> Result<(), String> {
    let mut settings = config::load();
    if let Some(switch) = switch {
        sounds::Pack::load(switch)?;
        settings.switch = switch.into();
    }
    let engine = Engine::new(settings);
    // Give the output stream a moment to open.
    thread::sleep(Duration::from_millis(200));
    let _ = engine.preview().join();
    thread::sleep(Duration::from_millis(300));
    Ok(())
}

fn set(name: &str, value: &str) -> Result<(), String> {
    let settings = config::load().with(name, value)?;
    if name == "switch" {
        sounds::Pack::load(value)?;
    }
    config::save(&settings);
    Ok(())
}
