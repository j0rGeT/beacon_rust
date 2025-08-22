use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use hound::WavWriter;
use std::error::Error;
use std::io::Cursor;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub fn record_audio(duration_secs: u64) -> Result<Vec<u8>, Box<dyn Error>> {
    let host = cpal::default_host();
    let input_device = host
        .default_input_device()
        .ok_or("No input device available")?;

    let config: cpal::StreamConfig = input_device.default_input_config()?.into();

    let spec = hound::WavSpec {
        channels: config.channels as u16,
        sample_rate: config.sample_rate.0 as u32,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let buffer = Arc::new(Mutex::new(Vec::new()));
    let writer_buffer = buffer.clone();

    let err_fn = |err| eprintln!("an error occurred on stream: {}", err);

    let stream = input_device.build_input_stream(
        &config,
        move |data: &[f32], _: &cpal::InputCallbackInfo| {
            let mut writer_buffer = writer_buffer.lock().unwrap();
            for &sample in data {
                let int_sample = (sample * i16::MAX as f32) as i16;
                writer_buffer.extend_from_slice(&int_sample.to_le_bytes());
            }
        },
        err_fn,
        None,
    )?;

    stream.play()?;
    std::thread::sleep(Duration::from_secs(duration_secs));
    stream.pause()?;

    let audio_data = buffer.lock().unwrap().clone();
    
    // 创建WAV文件
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = WavWriter::new(&mut cursor, spec)?;
        for chunk in audio_data.chunks_exact(2) {
            let sample = i16::from_le_bytes([chunk[0], chunk[1]]);
            writer.write_sample(sample)?;
        }
        writer.finalize()?;
    }

    Ok(cursor.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_recording() {
        // 测试短时间录音
        let result = record_audio(1);
        assert!(result.is_ok());
        
        let audio_data = result.unwrap();
        assert!(!audio_data.is_empty());
    }
}