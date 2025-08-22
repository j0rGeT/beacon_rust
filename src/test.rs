#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{execute_shell_command, list_files, download_file};

    #[tokio::test]
    async fn test_shell_command() {
        let result = execute_shell_command("echo hello").await;
        assert!(result.success);
        assert!(result.output.contains("hello"));
    }

    #[tokio::test]
    async fn test_list_files() {
        let result = list_files(".").await;
        assert!(result.success);
        assert!(result.output.contains("Cargo.toml"));
    }

    #[tokio::test]
    async fn test_download_file() {
        // Create a test file
        std::fs::write("test.txt", "hello world").unwrap();
        
        let result = download_file("test.txt").await;
        assert!(result.success);
        
        // Clean up
        std::fs::remove_file("test.txt").unwrap();
    }
}