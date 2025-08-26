use educationallsp::{decode_message, find_complete_message, handle_message};
use log::{error, info};
use simplelog::*;
use std::fs::File;
use std::io::{self, Read};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stdin = io::stdin();
    let mut buffer = Vec::new();

    WriteLogger::init(
        LevelFilter::Info,
        Config::default(),
        File::create("/Users/russellboley/git/educationallsp/app.log").unwrap(),
    )
    .unwrap();

    info!("Starting Educational LSP");

    loop {
        let mut chunk = [0u8; 1024];
        match stdin.read(&mut chunk)? {
            0 => break, // EOF
            n => buffer.extend_from_slice(&chunk[..n]),
        }

        // Process complete messages from buffer
        while let Some(message_end) = find_complete_message(&buffer) {
            let message_bytes = &buffer[..message_end];
            let result = decode_message(message_bytes);
            match result {
                Ok(t) => handle_message(t.0, &t.1),
                Err(e) => error!("Failed to decode message: {}", e),
            }
            buffer.drain(..message_end);
        }
    }

    Ok(())
}
