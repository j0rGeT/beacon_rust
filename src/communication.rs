use crate::beacon::BeaconInfo;
use crate::commands::Command;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::error::Error;

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandRequest {
    pub beacon_info: BeaconInfo,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandResponse {
    pub command: Option<Command>,
}

pub struct Communicator {
    client: Client,
    server_url: String,
}

impl Communicator {
    pub fn new(server_url: &str) -> Self {
        Self {
            client: Client::new(),
            server_url: server_url.to_string(),
        }
    }

    pub async fn fetch_command(
        &self,
        beacon_info: &BeaconInfo,
    ) -> Result<Option<Command>, Box<dyn Error>> {
        let request = CommandRequest {
            beacon_info: beacon_info.clone(),
        };

        let response = self
            .client
            .post(&self.server_url)
            .json(&request)
            .send()
            .await?;

        if response.status().is_success() {
            let command_response: CommandResponse = response.json().await?;
            Ok(command_response.command)
        } else {
            Ok(None)
        }
    }

    pub async fn send_result(&self, result: &CommandResult) -> Result<(), Box<dyn Error>> {
        let response_url = format!("{}/result", self.server_url.trim_end_matches("/command"));
        
        self.client
            .post(&response_url)
            .json(result)
            .send()
            .await?;

        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandResult {
    pub command_type: String,
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
}