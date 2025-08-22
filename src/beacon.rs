use crate::commands::Command;
use crate::communication::Communicator;
use serde::{Deserialize, Serialize};
use std::error::Error;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BeaconInfo {
    pub os: String,
    pub hostname: String,
    pub username: String,
    pub architecture: String,
}

pub struct DefensiveBeacon {
    communicator: Communicator,
    info: BeaconInfo,
}

impl DefensiveBeacon {
    pub fn new(server_url: &str) -> Self {
        Self {
            communicator: Communicator::new(server_url),
            info: Self::gather_system_info(),
        }
    }

    fn gather_system_info() -> BeaconInfo {
        BeaconInfo {
            os: std::env::consts::OS.to_string(),
            hostname: hostname::get()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            username: whoami::username(),
            architecture: std::env::consts::ARCH.to_string(),
        }
    }

    pub async fn check_for_commands(&self) -> Result<Option<Command>, Box<dyn Error>> {
        self.communicator.fetch_command(&self.info).await
    }

    pub async fn execute_command(&self, command: Command) {
        match command {
            Command::Shell(cmd) => self.execute_shell_command(&cmd).await,
            Command::FileList(path) => self.list_files(&path).await,
            Command::FileDownload(path) => self.download_file(&path).await,
            Command::FileUpload(path, content) => self.upload_file(&path, &content).await,
            Command::FileDelete(path) => self.delete_file(&path).await,
            Command::Screenshot => self.capture_screenshot().await,
            Command::AudioRecord(duration) => self.record_audio(duration).await,
            Command::ProcessList => self.list_processes().await,
            Command::ProcessKill(pid) => self.kill_process(pid).await,
            Command::SystemInfo => self.get_system_info().await,
        }
    }

    async fn execute_shell_command(&self, command: &str) {
        // Implementation in commands module
        crate::commands::execute_shell_command(command).await;
    }

    async fn list_files(&self, path: &str) {
        crate::commands::list_files(path).await;
    }

    async fn download_file(&self, path: &str) {
        crate::commands::download_file(path).await;
    }

    async fn capture_screenshot(&self) {
        crate::commands::capture_screenshot().await;
    }

    async fn record_audio(&self, duration: u64) {
        crate::commands::record_audio(duration).await;
    }

    async fn upload_file(&self, path: &str, content: &str) {
        crate::commands::upload_file(path, content).await;
    }

    async fn delete_file(&self, path: &str) {
        crate::commands::delete_file(path).await;
    }

    async fn list_processes(&self) {
        crate::commands::list_processes().await;
    }

    async fn kill_process(&self, pid: u32) {
        crate::commands::kill_process(pid).await;
    }

    async fn get_system_info(&self) {
        crate::commands::get_system_info().await;
    }
}