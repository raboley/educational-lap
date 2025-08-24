#![feature(test)]
extern crate test;

use serde::{Serialize, de::DeserializeOwned};

fn main() {
    println!("Hello, world!");
}

fn encode_message(msg: impl DeserializeOwned + Serialize) -> Result<String, serde_json::Error> {
    let content = serde_json::to_string(&msg)?;
    Ok(format!(
        "Content-Length: {}\r\n\r\n{}",
        content.as_bytes().len(),
        content
    ))
}

fn decode_message<T>(msg: &[u8]) -> Result<T, String>
where
    T: DeserializeOwned,
{
    // Find the separator between headers and body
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
    use crate::{decode_message, encode_message, get_content_length};
    use serde::{Deserialize, Serialize};
    use test::Bencher;

    #[derive(Serialize, Deserialize, PartialEq, Debug)]
    struct Hello {
        hello: String,
    }

    #[test]
    fn encode_message_sends_message() {
        let expected = "Content-Length: 17\r\n\r\n{\"hello\":\"world\"}";

        let msg = Hello {
            hello: "world".to_owned(),
        };
        let actual = encode_message(msg).expect("Failed to encode message");

        assert_eq!(expected, actual)
    }

    #[test]
    fn get_content_length_gets_the_length() {
        let expected = 17;
        let msg = b"Content-Length: 17\r\n\r\n{\"hello\":\"world\"}";
        let pos = b"Content-Length: 17".len();

        let actual = get_content_length(msg, pos).expect("failed to get content length");

        assert_eq!(expected, actual)
    }

    #[bench]
    fn bench_decode_message(b: &mut Bencher) {
        let msg = b"Content-Length: 17\r\n\r\n{\"hello\":\"world\"}";
        b.iter(|| {
            test::black_box(decode_message::<Hello>(msg).expect("failed to get content length"))
        })
    }

    #[test]
    fn decode_message_decodes_message() {
        let expected = Hello {
            hello: "world".to_owned(),
        };
        let msg = b"Content-Length: 17\r\n\r\n{\"hello\":\"world\"}";

        let actual: Hello = decode_message(msg).expect("failed to decode message");

        assert_eq!(expected, actual)
    }

    #[bench]
    fn bench_decode_message_large_payload(b: &mut Bencher) {
        let large_string = "x".repeat(10000);
        let hello = Hello {
            hello: large_string,
        };
        let encoded = encode_message(hello).expect("failed to encode");
        let msg = encoded.as_bytes();

        b.iter(|| test::black_box(decode_message::<Hello>(msg).expect("failed to decode")))
    }
}
