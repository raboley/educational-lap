use educationallsp::{find_complete_message, handle_message};
use log::info;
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
            let message_bytes = buffer.drain(..message_end).collect::<Vec<u8>>();
            handle_message(&message_bytes);
        }
    }

    Ok(())
}
