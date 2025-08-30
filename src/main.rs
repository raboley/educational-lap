use educationallsp::{State, decode_message, find_complete_message, handle_message};
use env_logger::{Builder, Target};
use log::{error, info};
use std::fs::OpenOptions;
use std::io::{self, Read, stdout};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stdin = io::stdin();
    let mut buffer = Vec::new();

    // Configure env_logger to write to file
    let log_file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open("/Users/russellboley/git/educationallsp/app.log")?;

    // Configure env_logger with fallback to INFO if no RUST_LOG is set
    let mut builder = Builder::new();

    if std::env::var("RUST_LOG").is_ok() {
        builder.parse_default_env();
    } else {
        builder.filter_level(log::LevelFilter::Info);
    }

    builder.target(Target::Pipe(Box::new(log_file))).init();

    let mut state = State::new();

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
                Ok(t) => handle_message(&mut stdout(), &mut state, t.0, &t.1),
                Err(e) => error!("Failed to decode message: {}", e),
            }
            buffer.drain(..message_end);
        }
    }

    Ok(())
}
