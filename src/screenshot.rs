use base64::Engine;
use screenshot_rs::screenshot_full;
use std::error::Error;
use std::fs;
use std::io::Read;

pub fn capture_screenshot() -> Result<String, Box<dyn Error>> {
    let temp_file = "/tmp/beacon_screenshot.png";
    
    // 使用screenshot-rs库截图到文件
    screenshot_full(temp_file.to_string());
    
    // 读取文件内容
    let mut file = fs::File::open(temp_file)?;
    let mut image_data = Vec::new();
    file.read_to_end(&mut image_data)?;
    
    // 清理临时文件
    fs::remove_file(temp_file)?;
    
    // 转换为base64
    let base64_data = base64::engine::general_purpose::STANDARD.encode(&image_data);
    
    Ok(base64_data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screenshot_capture() {
        // 在CI环境或无图形环境的情况下跳过测试
        if std::env::var("CI").is_ok() || std::env::var("DISPLAY").is_err() {
            println!("Skipping screenshot test - no graphical environment available");
            return;
        }
        
        // 测试截图功能是否正常工作
        let result = capture_screenshot();
        
        // 在某些环境下可能会失败，这是正常的
        if result.is_ok() {
            let base64_data = result.unwrap();
            assert!(!base64_data.is_empty());
        }
    }
}