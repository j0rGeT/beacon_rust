use base64::Engine;
use serde::{Deserialize, Serialize};
use std::process::Command as ProcessCommand;
use std::fs;

#[derive(Debug, Serialize, Deserialize)]
pub enum Command {
    Shell(String),
    FileList(String),
    FileDownload(String),
    FileUpload(String, String), // path + base64 content
    FileDelete(String),
    Screenshot,
    AudioRecord(u64),
    ProcessList,
    ProcessKill(u32),
    SystemInfo,
}

pub async fn execute_shell_command(cmd: &str) -> CommandResult {
    let output = if cfg!(target_os = "windows") {
        ProcessCommand::new("cmd")
            .args(["/C", cmd])
            .output()
    } else {
        ProcessCommand::new("sh")
            .args(["-c", cmd])
            .output()
    };

    match output {
        Ok(output) => CommandResult {
            command_type: "shell".to_string(),
            success: output.status.success(),
            output: String::from_utf8_lossy(&output.stdout).to_string(),
            error: if output.status.success() {
                None
            } else {
                Some(String::from_utf8_lossy(&output.stderr).to_string())
            },
        },
        Err(e) => CommandResult {
            command_type: "shell".to_string(),
            success: false,
            output: String::new(),
            error: Some(e.to_string()),
        },
    }
}

pub async fn list_files(path: &str) -> CommandResult {
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(e) => {
            return CommandResult {
                command_type: "file_list".to_string(),
                success: false,
                output: String::new(),
                error: Some(e.to_string()),
            }
        }
    };

    let mut file_list = Vec::new();
    for entry in entries {
        match entry {
            Ok(entry) => {
                let file_name = entry.file_name().to_string_lossy().to_string();
                let metadata = entry.metadata();
                let file_type = if metadata.as_ref().map(|m| m.is_dir()).unwrap_or(false) {
                    "DIR"
                } else {
                    "FILE"
                };
                let size = metadata.map(|m| m.len()).unwrap_or(0);
                file_list.push(format!("{} {} {}", file_type, size, file_name));
            }
            Err(e) => {
                file_list.push(format!("ERROR: {}", e));
            }
        }
    }

    CommandResult {
        command_type: "file_list".to_string(),
        success: true,
        output: file_list.join("\n"),
        error: None,
    }
}

pub async fn download_file(path: &str) -> CommandResult {
    match fs::read(path) {
        Ok(content) => {
            let base64_content = base64::engine::general_purpose::STANDARD.encode(&content);
            CommandResult {
                command_type: "file_download".to_string(),
                success: true,
                output: base64_content,
                error: None,
            }
        }
        Err(e) => CommandResult {
            command_type: "file_download".to_string(),
            success: false,
            output: String::new(),
            error: Some(e.to_string()),
        },
    }
}

pub async fn record_audio(duration: u64) -> CommandResult {
    match crate::audio::record_audio(duration) {
        Ok(audio_data) => {
            let base64_data = base64::engine::general_purpose::STANDARD.encode(&audio_data);
            CommandResult {
                command_type: "audio_record".to_string(),
                success: true,
                output: base64_data,
                error: None,
            }
        }
        Err(e) => CommandResult {
            command_type: "audio_record".to_string(),
            success: false,
            output: String::new(),
            error: Some(e.to_string()),
        },
    }
}

pub async fn capture_screenshot() -> CommandResult {
    match crate::screenshot::capture_screenshot() {
        Ok(base64_data) => CommandResult {
            command_type: "screenshot".to_string(),
            success: true,
            output: base64_data,
            error: None,
        },
        Err(e) => CommandResult {
            command_type: "screenshot".to_string(),
            success: false,
            output: String::new(),
            error: Some(e.to_string()),
        },
    }
}

pub async fn upload_file(path: &str, base64_content: &str) -> CommandResult {
    match base64::engine::general_purpose::STANDARD.decode(base64_content) {
        Ok(content) => match fs::write(path, content) {
            Ok(_) => CommandResult {
                command_type: "file_upload".to_string(),
                success: true,
                output: format!("File uploaded successfully to {}", path),
                error: None,
            },
            Err(e) => CommandResult {
                command_type: "file_upload".to_string(),
                success: false,
                output: String::new(),
                error: Some(e.to_string()),
            },
        },
        Err(e) => CommandResult {
            command_type: "file_upload".to_string(),
            success: false,
            output: String::new(),
            error: Some(e.to_string()),
        },
    }
}

pub async fn delete_file(path: &str) -> CommandResult {
    match fs::remove_file(path) {
        Ok(_) => CommandResult {
            command_type: "file_delete".to_string(),
            success: true,
            output: format!("File deleted successfully: {}", path),
            error: None,
        },
        Err(e) => CommandResult {
            command_type: "file_delete".to_string(),
            success: false,
            output: String::new(),
            error: Some(e.to_string()),
        },
    }
}

pub async fn list_processes() -> CommandResult {
    use sysinfo::System;
    
    let mut system = System::new_all();
    system.refresh_all();
    
    let mut process_info = Vec::new();
    
    for (pid, process) in system.processes() {
        process_info.push(format!(
            "PID: {}, Name: {}, CPU: {:.1}%, Memory: {} KB",
            pid,
            process.name(),
            process.cpu_usage(),
            process.memory()
        ));
    }
    
    CommandResult {
        command_type: "process_list".to_string(),
        success: true,
        output: process_info.join("\n"),
        error: None,
    }
}

pub async fn kill_process(pid: u32) -> CommandResult {
    #[cfg(unix)]
    {
        
        let result = unsafe { libc::kill(pid as i32, libc::SIGTERM) };
        if result == 0 {
            CommandResult {
                command_type: "process_kill".to_string(),
                success: true,
                output: format!("Process {} killed successfully", pid),
                error: None,
            }
        } else {
            CommandResult {
                command_type: "process_kill".to_string(),
                success: false,
                output: String::new(),
                error: Some(std::io::Error::last_os_error().to_string()),
            }
        }
    }
    
    #[cfg(windows)]
    {
        use std::process::Command;
        
        match Command::new("taskkill").args(["/PID", &pid.to_string(), "/F"]).output() {
            Ok(output) => {
                if output.status.success() {
                    CommandResult {
                        command_type: "process_kill".to_string(),
                        success: true,
                        output: format!("Process {} killed successfully", pid),
                        error: None,
                    }
                } else {
                    CommandResult {
                        command_type: "process_kill".to_string(),
                        success: false,
                        output: String::from_utf8_lossy(&output.stderr).to_string(),
                        error: Some(String::from_utf8_lossy(&output.stderr).to_string()),
                    }
                }
            }
            Err(e) => CommandResult {
                command_type: "process_kill".to_string(),
                success: false,
                output: String::new(),
                error: Some(e.to_string()),
            },
        }
    }
}

pub async fn get_system_info() -> CommandResult {
    use sysinfo::System;
    
    let system = System::new_all();
    
    let info = format!(
        "OS: {}\nHostname: {}\nUsername: {}\nCPU Cores: {}\nTotal Memory: {} MB\nUsed Memory: {} MB",
        std::env::consts::OS,
        hostname::get().unwrap_or_default().to_string_lossy(),
        whoami::username(),
        system.cpus().len(),
        system.total_memory() / 1024 / 1024,
        system.used_memory() / 1024 / 1024
    );
    
    CommandResult {
        command_type: "system_info".to_string(),
        success: true,
        output: info,
        error: None,
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandResult {
    pub command_type: String,
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
}