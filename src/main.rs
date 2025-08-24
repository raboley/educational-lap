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

#[cfg(test)]
mod tests {
    use crate::encode_message;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize)]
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
}
