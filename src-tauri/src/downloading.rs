use tauri::{AppHandle, Manager};
use tauri::path::BaseDirectory;
use reqwest::Client;
use zip::read::ZipArchive;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use futures_util::StreamExt;
use crate::apps::pure_run_command;
use super::json::APP_ID;

use super::logs::error as l_err;
use super::logs::debug as l_debug;
use super::logs::success as l_success;

#[tauri::command]
pub async fn download_to_custom_dir(
    app: AppHandle,
    url: String,
    file_path: String,
    file_name: String,
) -> Result<String, String> {
    /*
     * Downloads a file to a custom directory specified by the code.
     * 
     * Arguments:
     *     url(str): The URL of the file to download.
     *     file_path(str): The path to save the downloaded file.
     *     file_name(str): The file name to set as temporary.
     * 
     * Returns:
     *     str: The path to the downloaded file.
     */

    l_debug("Check if it's not a .zip file and check if 7z exists");
    if !file_name.contains(".zip") && !does_sevenz_exist() {
        l_err("Looks like you don't have 7z for this file extension! Go to settings and download 7z.");
        return Err(format!("Looks like you don't have 7z for this file extension! Go to settings and download 7z."));
    }

    l_debug(&format!("Starting download for {}", url));

    l_debug("Resolve the base directory for the downloads");
    let base = app
        .path()
        .resolve("solar_lanucher_downloads", BaseDirectory::Home)
        .map_err(|e| {
            l_err(&format!("Failed to resolve base dir: {e}"));
            format!("Failed to resolve base dir: {e}")
        })?;

    l_debug("Create the base directory if it doesn't exist");
    tokio::fs::create_dir_all(&base)
        .await
        .map_err(|e| {
            l_err(&format!("Failed to create directory: {e}"));
            format!("Failed to create directory: {e}")
        })?;

    l_debug("Self explainatory.");
    let zip_path = base.join(file_name);

    l_debug("Download the file from the URL");
    let client = Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| {
            l_err(&format!("Request failed: {e}"));
            format!("Request failed: {e}")
        })?;

    l_debug("Check if the response is successful");
    if !response.status().is_success() {
        l_err(&format!("HTTP error: {}", response.status()));
        return Err(format!("HTTP error: {}", response.status()));
    }

    l_debug("Read the response body");
    let mut stream = response.bytes_stream();

    l_debug("Save the file to the target path");
    {
        let mut file = File::create(&zip_path)
            .map_err(|e| {
                l_err(&format!("Failed to create file: {e}"));
                format!("Failed to create file: {e}")
            })?;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| {
                l_err(&format!("Failed to read response: {e}"));
                format!("Failed to read response: {e}")
            })?;
            file.write_all(&chunk)
                .map_err(|e| {
                    l_err(&format!("Failed to write file: {e}"));
                    format!("Failed to write file: {e}")
                })?;
        }
        file.flush()
            .map_err(|e| {
                l_err(&format!("Failed to flush file: {e}"));
                format!("Failed to flush file: {e}")
            })?;
    }

    l_debug("Unzip the file");

    if does_sevenz_exist() {
        l_debug("Using 7zip");
        let cmdoutput = sevenz_unzip_file(
            zip_path.to_str().ok_or("Invalid zip path")?,
            &file_path,
        ).await?;
        l_debug(&format!("{cmdoutput}"));
    } else {
        l_debug("Using `zip` package from rust");
        pkg_unzip_file(
            zip_path.to_str().ok_or("Invalid zip path")?,
            &file_path,
        ).map_err(|e| {
            l_err(&format!("Unzip failed: {e}"));
            format!("Unzip failed: {e}")
        })?;
    }

    l_debug("Delete the zip");
    std::fs::remove_file(zip_path).map_err(|e| {
        l_err(&format!("Failed to delete zip: {e}"));
        format!("Failed to delete zip: {e}")
    })?;

    l_debug("Return the path to the downloaded file");
    l_success("Download done!");
    Ok(file_path)
}

fn pkg_unzip_file(zip_path: &str, target_dir: &str) -> zip::result::ZipResult<()> {
    /*
     * This function unzips the file through the `zip` library, and unzips
     * it at the targetted library from `target_dir`.
     * 
     * Returns:
     *    zip::result::ZipResult<()> -> true if everything went right, false if everything went wrong.
     */

    let file = File::open(zip_path)?;
    let mut archive = ZipArchive::new(file)?;

    std::fs::create_dir_all(target_dir)?;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let outpath = Path::new(target_dir).join(file.mangled_name());

        if file.name().ends_with('/') {
            std::fs::create_dir_all(&outpath)?;
        } else {
            if let Some(parent) = outpath.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut outfile = File::create(&outpath)?;
            std::io::copy(&mut file, &mut outfile)?;
        }
    }

    l_success("zip crate was able to operate.");
    Ok(())
}

async fn sevenz_unzip_file(zip_path: &str, target_dir: &str) -> Result<String, String> {
    /*
     * This function unzips the file through the user's 7z CLI,
     * and unzips it at the targetted library from `target_dir`.
     * 
     * Returns:
     *    Result<String, String> -> returns a string if it's good or bad.
     */

    let config_dir = dirs::config_dir().ok_or("Could not determine config directory")?;
    let app_dir = config_dir.join(APP_ID);
    let os = std::env::consts::OS;
    let executable;

    if os == "windows" { executable = "7z.exe"; }
    else if os == "linux" { executable = "7za-linux"; }
    else if os == "macos" { executable = "7za-mac"; }
    else { return Err(format!("Unsupported operating system: {os}")); }

    let exe = app_dir.join(&executable);
    let exe_str = exe.to_string_lossy().to_string();
    let zip = if cfg!(windows) { zip_path.replace("/", "\\") } else { zip_path.to_string() };
    let target = if cfg!(windows) { target_dir.replace("/", "\\") } else { target_dir.to_string() };

    let args = vec!["x".to_string(), zip, format!("-o{}", target)];
    l_debug(&format!("Running: {} {:?}", exe_str, args));
    let output = pure_run_command(exe_str, args).await?;

    l_success("7zip was able to operate.");
    Ok(output)
}

fn does_sevenz_exist() -> bool {
    /*
     * This functions checks if 7z exists or not.
     * 
     * Returns:
     *    bool -> true if yes, false if no
     */

    let config_dir = dirs::config_dir().expect("Could not determine config directory");
    let app_dir = config_dir.join(APP_ID);

    let os = std::env::consts::OS;
    let mut executable = "";

    if os == "windows" { executable = "7z.exe"; }
    else if os == "linux" { executable = "7za-linux"; }
    else if os == "macos" { executable = "7za-mac"; }
    if executable == "" { return false; }

    l_debug(&format!("Checking: {}", config_dir.join(executable).to_string_lossy()));
    app_dir.join(executable).exists()
}
