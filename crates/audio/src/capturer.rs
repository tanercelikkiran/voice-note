use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::Arc;
use tokio::sync::mpsc;
use voice_note_core::types::AudioChunk;

use crate::ring_buffer::RingBuffer;

pub struct CaptureConfig {
    pub sample_rate: u32,
    pub channels: u16,
    pub chunk_size: usize,
    pub buffer_capacity: usize,
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            sample_rate: 16000,
            channels: 1,
            chunk_size: 1600,       // 100ms at 16kHz
            buffer_capacity: 65536, // ~4 seconds at 16kHz mono
        }
    }
}

pub struct CpalCapturer {
    config: CaptureConfig,
    ring_buffer: Arc<RingBuffer>,
    rx: Option<mpsc::Receiver<AudioChunk>>,
    stream: Option<cpal::Stream>,
}

impl CpalCapturer {
    pub fn new(config: CaptureConfig) -> anyhow::Result<Self> {
        let ring_buffer = Arc::new(RingBuffer::new(config.buffer_capacity));
        Ok(Self {
            config,
            ring_buffer,
            rx: None,
            stream: None,
        })
    }

    pub fn start(&mut self) -> anyhow::Result<()> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| anyhow::anyhow!("No input device found"))?;

        let cpal_config = cpal::StreamConfig {
            channels: self.config.channels,
            sample_rate: cpal::SampleRate(self.config.sample_rate),
            buffer_size: cpal::BufferSize::Default,
        };

        let ring = Arc::clone(&self.ring_buffer);
        let (tx, rx) = mpsc::channel(32);
        let chunk_size = self.config.chunk_size;

        let ring_clone = Arc::clone(&ring);
        let sample_rate = self.config.sample_rate;
        tokio::spawn(async move {
            let mut buf = vec![0i16; chunk_size];
            loop {
                let n = ring_clone.read(&mut buf);
                if n > 0 {
                    let chunk = AudioChunk {
                        samples: buf[..n].to_vec(),
                        sample_rate,
                        timestamp: chrono::Utc::now(),
                    };
                    if tx.send(chunk).await.is_err() {
                        break;
                    }
                } else {
                    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                }
            }
        });

        let stream = device.build_input_stream(
            &cpal_config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let i16_samples: Vec<i16> = data
                    .iter()
                    .map(|&s| (s * i16::MAX as f32) as i16)
                    .collect();
                ring.write(&i16_samples);
            },
            |err| {
                tracing::error!("Audio capture error: {}", err);
            },
            None,
        )?;

        stream.play()?;

        self.stream = Some(stream);
        self.rx = Some(rx);
        Ok(())
    }

    pub fn stop(&mut self) {
        self.stream.take();
        self.rx.take();
    }

    pub async fn next_chunk(&mut self) -> Option<AudioChunk> {
        match &mut self.rx {
            Some(rx) => rx.recv().await,
            None => None,
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.config.sample_rate
    }
}
