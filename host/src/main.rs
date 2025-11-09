//! DBCN Daemon Entrypoint
//! Handles startup, configuration loading, and daemon runtime control.

use std::{env, path::PathBuf, process::ExitCode, time::Instant};

#[tokio::main]
async fn main() -> ExitCode {
    let start = Instant::now();
    setup_panic_hook();
    init_logging();

    /* --- Parse CLI args --- */
    let config_path =
        parse_config_path_from_args().unwrap_or_else(|| PathBuf::from("config/dev.yaml"));
    log::info!("Using config: {}", config_path.display());

    /* --- Load configuration --- */
    let config = match app::config::load_config(&config_path).await {
        Ok(cfg) => cfg,
        Err(e) => {
            log::error!("Config load failed: {}", e);
            return ExitCode::FAILURE;
        }
    };

    /* --- Bootstrap & run application --- */
    let mut app = match app::bootstrap::init(config).await {
        Ok(a) => a,
        Err(e) => {
            log::error!("Bootstrap failed: {}", e);
            return ExitCode::FAILURE;
        }
    };

    log::info!("Starting DBCN daemon...");
    match app.run().await {
        Ok(_) => {
            log::info!("Shutdown complete (uptime: {:.2?})", start.elapsed());
            ExitCode::SUCCESS
        }
        Err(e) => {
            log::error!("Daemon terminated: {}", e);
            ExitCode::FAILURE
        }
    }
}

/* ----------------------------------------------------------
 * Panic / Logging
 * ---------------------------------------------------------- */

fn setup_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        eprintln!("[PANIC] {}", info);
        if let Some(location) = info.location() {
            eprintln!("at {}:{}", location.file(), location.line());
        }
    }));
}

fn init_logging() {
    /* Initialize env_logger if not already set.
       Safe against double-init during tests or subcommands. */
    if log::set_boxed_logger(Box::new(env_logger::Logger::from_default_env())).is_err() {
        log::warn!("Logger already initialized; skipping reinit.");
    } else {
        log::set_max_level(log::LevelFilter::Info);
    }
}

/* ----------------------------------------------------------
 * CLI argument parsing
 * ---------------------------------------------------------- */

fn parse_config_path_from_args() -> Option<PathBuf> {
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => print_usage_and_exit(),
            "-v" | "--version" => print_version_and_exit(),
            s if !s.starts_with('-') => return Some(PathBuf::from(s)),
            _ => {
                eprintln!("Unknown option: {}", arg);
                print_usage_and_exit();
            }
        }
    }
    None
}

fn print_usage_and_exit() -> ! {
    eprintln!("Usage: dbcn [config_path] [--help] [--version]");
    std::process::exit(0);
}

fn print_version_and_exit() -> ! {
    println!("DBCN daemon (version: dev)");
    std::process::exit(0);
}

/* ----------------------------------------------------------
 * App module
 * ---------------------------------------------------------- */
mod core;
mod app;
