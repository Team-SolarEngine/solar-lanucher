use colored::Colorize;
use std::fmt::Display;

/// this just builds the log with this format
///   [  Success  ] cute mode; initiated
///   [   Debug   ] windows when webview
///   [  Warning  ] your mum
///   [   Error   ] I think your downloading failed
///   [   Info    ] you have 10 tabs of p
fn build_log(log_type: impl Display, log_msg: &str) {
    if log_msg == "" { return };
    println!(
        "{} {}",
        format!("[{:^11}]", log_type),
        log_msg.bright_white().bold()
    );
}

/// used when something is right instead of left!!!
/// yay!!! it works like a charm!!!
#[tauri::command]
pub fn success(msg: &str) {
    build_log("Success".green().bold(), msg);
}

/// used for when testing debug whenever something goes
/// wrong or something goes right and checking just in case™
#[tauri::command]
pub fn debug(msg: &str) {
    build_log("Debug".bright_black().bold(), msg);
}

/// used for when there's something important gotta know
/// but also just a warning and might break in the future
#[tauri::command]
pub fn warning(msg: &str) {
    build_log("Warning".yellow().bold(), msg);
}

/// used for when an error occurrs unexpectedly
/// very important and evil red
#[tauri::command]
pub fn error(msg: &str) {
    build_log("Error".red().bold(), msg);
}

/// used for information when something is quite important
/// but not that important unlike debug
#[tauri::command]
pub fn info(msg: &str) {
    build_log("Info".blue().bold(), msg);
}