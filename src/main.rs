mod audio;
mod beacon;
mod commands;
mod communication;
mod screenshot;

#[cfg(test)]
mod test;

use beacon::DefensiveBeacon;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let beacon = DefensiveBeacon::new("http://localhost:8080/command");
    
    loop {
        match beacon.check_for_commands().await {
            Ok(Some(command)) => {
                beacon.execute_command(command).await;
            }
            Ok(None) => {
                // No commands available, sleep and check again
                sleep(Duration::from_secs(30)).await;
            }
            Err(e) => {
                eprintln!("Error checking for commands: {}", e);
                sleep(Duration::from_secs(60)).await;
            }
        }
    }
}