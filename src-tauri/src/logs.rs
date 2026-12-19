use colored::Colorize;
use std::fmt::Display;

fn build_log(log_type: impl Display, log_msg: &str) {
    println!(
        "{} {}",
        format!("[ {} ]", log_type),
        log_msg.bright_white().bold()
    );
}

#[tauri::command]
pub fn success(msg: &str) {
    build_log("Success".green().bold(), msg);
}

#[tauri::command]
pub fn debug(msg: &str) {
    build_log("Debug".bright_black().bold(), msg);
}

#[tauri::command]
pub fn warning(msg: &str) {
    build_log("Warning".yellow().bold(), msg);
}

#[tauri::command]
pub fn error(msg: &str) {
    build_log("Error".red().bold(), msg);
}

#[tauri::command]
pub fn info(msg: &str) {
    build_log("Info".blue().bold(), msg);
}