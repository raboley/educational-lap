#![feature(test)]
extern crate test;

use log::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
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

// log to a file

fn find_complete_message(buffer: &[u8]) -> Option<usize> {
    info!("looking for complete message");
    let separator = b"\r\n\r\n";
    let pos = buffer
        .windows(separator.len())
        .position(|window| window == separator)?;

    let content_length = get_content_length(buffer, pos).ok()?;
    let message_end = pos + separator.len() + content_length;

    if message_end <= buffer.len() {
        info!("Found a full message");
        Some(message_end)
    } else {
        info!("Not a complete message");
        None
    }
}

fn handle_message(msg: &[u8]) {
    info!("{:#}", String::from_utf8_lossy(msg));
    match decode_message(msg) {
        Ok(base_msg) => {
            info!("Received method: {}", base_msg.method);
        }
        Err(e) => error!("Error decoding message: {}", e),
    }
}

fn encode_message(msg: impl DeserializeOwned + Serialize) -> Result<String, serde_json::Error> {
    let content = serde_json::to_string(&msg)?;
    Ok(format!(
        "Content-Length: {}\r\n\r\n{}",
        content.as_bytes().len(),
        content
    ))
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
struct BaseMessage {
    method: String,
}

fn decode_message(msg: &[u8]) -> Result<BaseMessage, String> {
    let separator = b"\r\n\r\n";
    let Some(pos) = msg
        .windows(separator.len())
        .position(|window| window == separator)
    else {
        return Err(r"Failed to find \r\n\r\n separator in bytes".to_owned());
    };

    let content_length: usize = get_content_length(msg, pos)?;
    let json_start = pos + separator.len();
    let json_end = json_start + content_length;

    if json_end > msg.len() {
        return Err("Content-Length exceeds message length".to_owned());
    }

    let json_bytes = &msg[json_start..json_end];

    // Deserialize the JSON
    let result = serde_json::from_slice(json_bytes);
    match result {
        Ok(t) => return Ok(t),
        Err(e) => return Err(format!("Could not parse json: {}", e.to_string())),
    }
}

fn get_content_length(msg: &[u8], pos: usize) -> Result<usize, String> {
    let content_length_bytes = &msg["Content-Length: ".as_bytes().len()..pos];
    let content_length_str = std::str::from_utf8(content_length_bytes)
        .map_err(|_| "Invalid UTF-8 in content length".to_owned())?;

    let content_length: usize = content_length_str
        .trim()
        .parse()
        .map_err(|_| "Failed to parse content length".to_owned())?;

    Ok(content_length)
}

#[cfg(test)]
mod tests {
    use crate::{BaseMessage, decode_message, encode_message, get_content_length};
    use test::Bencher;

    #[test]
    fn encode_message_sends_message() {
        let expected = "Content-Length: 22\r\n\r\n{\"method\":\"something\"}";

        let msg = BaseMessage {
            method: "something".to_owned(),
        };
        let actual = encode_message(msg).expect("Failed to encode message");

        assert_eq!(expected, actual)
    }

    #[test]
    fn get_content_length_gets_the_length() {
        let expected = 23;
        let msg = b"Content-Length: 23\r\n\r\n{\"method\":\"initialize\"}";
        let pos = b"Content-Length: 23".len();

        let actual = get_content_length(msg, pos).expect("failed to get content length");

        assert_eq!(expected, actual)
    }

    #[bench]
    fn bench_decode_message(b: &mut Bencher) {
        let msg = b"Content-Length: 23\r\n\r\n{\"method\":\"initialize\"}";
        b.iter(|| test::black_box(decode_message(msg).expect("failed to decode message")))
    }

    #[test]
    fn decode_message_decodes_message() {
        let expected = BaseMessage {
            method: "initialize".to_owned(),
        };
        let msg = b"Content-Length: 23\r\n\r\n{\"method\":\"initialize\"}";

        let actual = decode_message(msg).expect("failed to decode message");

        assert_eq!(expected, actual)
    }

    #[bench]
    fn bench_decode_message_large_payload(b: &mut Bencher) {
        let large_string = "x".repeat(10000);
        let base_msg = BaseMessage {
            method: large_string,
        };
        let encoded = encode_message(base_msg).expect("failed to encode");
        let msg = encoded.as_bytes();

        b.iter(|| test::black_box(decode_message(msg).expect("failed to decode")))
    }
}
