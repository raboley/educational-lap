use std::io::Write;

use log::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{
    State,
    lsp::{
        CodeActionRequest, CompletionRequest, DefinitionRequest, HoverRequest, InitializeRequest,
        InitializeResponse, Notification, NotificationType, PublishDiagnosticsNotification,
        PublishDiagnosticsParams, TextDocumentDidChangeNotification,
        TextDocumentDidOpenNotification,
    },
};

pub fn find_complete_message(buffer: &[u8]) -> Option<usize> {
    let separator = b"\r\n\r\n";
    let pos = buffer
        .windows(separator.len())
        .position(|window| window == separator)?;

    let content_length = get_content_length(buffer, pos).ok()?;
    let message_end = pos + separator.len() + content_length;

    if message_end <= buffer.len() {
        Some(message_end)
    } else {
        None
    }
}

pub fn handle_message<W: Write>(writer: &mut W, state: &mut State, method: String, msg: &[u8]) {
    info!("Recieved msg with method: {}", method);
    match serde_json::from_slice::<serde_json::Value>(msg) {
        Ok(json) => debug!("recieved: {:#}", json),
        Err(_) => debug!("{}", String::from_utf8_lossy(msg)), //
    };

    match method.into() {
        NotificationType::Initialize => {
            let Ok(req) = serde_json::from_slice::<InitializeRequest>(msg) else {
                error!("couldn't parse initialize method");
                return;
            };

            debug!("got initialize request: {:#?}", req);

            if let Some(client_info) = req.params.client_info {
                info!(
                    "connected to client: {}, version: {}",
                    client_info.name,
                    client_info.version.unwrap_or("Unknown".to_string())
                )
            } else {
                error!("couldn't get client_info from request: {}", req.request.id)
            }

            let msg = InitializeResponse::new(req.request.id);
            write_response(writer, msg, &req.request.id)
        }
        NotificationType::TextDocumentDidOpen => {
            let req = match serde_json::from_slice::<TextDocumentDidOpenNotification>(msg) {
                Ok(req) => req,
                Err(e) => return error!("couldn't parse textDocument/didOpen method: {}", e),
            };

            debug!("got textDocument/didOpen request: {:#?}", req);

            let text_document = req.params.text_document;
            info!("Opened: {}", text_document.uri,);

            let diagnostics = state.open_document(text_document.uri.clone(), text_document.text);
            let msg = PublishDiagnosticsNotification {
                notification: Notification {
                    rpc: "2.0".to_string(),
                    method: "textDocument/publishDiagnostics".to_string(),
                },
                params: PublishDiagnosticsParams {
                    uri: text_document.uri,
                    diagnostics,
                },
            };
            write_response(writer, msg, &0);
        }
        NotificationType::TextDocumentDidChange => {
            let req = match serde_json::from_slice::<TextDocumentDidChangeNotification>(msg) {
                Ok(req) => req,
                Err(e) => return error!("couldn't parse textDocument/didChange method: {}", e),
            };

            debug!("got textDocument/didChange request: {:#?}", req);

            let text_document = req.params;

            // Process all content changes
            for change in &text_document.content_changes {
                info!(
                    "Changed: {}",
                    text_document.text_document.text_document_identifier.uri,
                );
                let diagnostics = state.update_document(
                    text_document
                        .text_document
                        .text_document_identifier
                        .uri
                        .clone(),
                    change.text.clone(),
                );
                let msg = PublishDiagnosticsNotification {
                    notification: Notification {
                        rpc: "2.0".to_string(),
                        method: "textDocument/publishDiagnostics".to_string(),
                    },
                    params: PublishDiagnosticsParams {
                        uri: text_document
                            .text_document
                            .text_document_identifier
                            .uri
                            .clone(),
                        diagnostics,
                    },
                };
                write_response(writer, msg, &0);
            }
        }
        NotificationType::TextDocumentHover => {
            let req = match serde_json::from_slice::<HoverRequest>(msg) {
                Ok(req) => req,
                Err(e) => return error!("couldn't parse textDocument/hover method: {}", e),
            };

            debug!("got method request: {:#?}", req);

            let response = state.hover(
                req.request.id,
                req.params.text_document_position_params.text_document.uri,
                req.params.text_document_position_params.position,
            );
            write_response(writer, response, &req.request.id);
        }
        NotificationType::TextDocumentDefinition => {
            let req = match serde_json::from_slice::<DefinitionRequest>(msg) {
                Ok(req) => req,
                Err(e) => return error!("couldn't parse textDocument/definition method: {}", e),
            };

            debug!("got method request: {:#?}", req);

            let response = state.definition(
                req.request.id,
                req.params.text_document_position_params.text_document.uri,
                req.params.text_document_position_params.position,
            );
            write_response(writer, response, &req.request.id);
        }
        NotificationType::TextDocumentCodeAction => {
            let req = match serde_json::from_slice::<CodeActionRequest>(msg) {
                Ok(req) => req,
                Err(e) => return error!("couldn't parse textDocument/codeAction method: {}", e),
            };

            debug!("got method request: {:#?}", req);

            let response = state.code_action(req.request.id, req.params.text_document.uri);
            write_response(writer, response, &req.request.id);
        }
        NotificationType::TextDocumentCompletion => {
            let req = match serde_json::from_slice::<CompletionRequest>(msg) {
                Ok(req) => req,
                Err(e) => return error!("couldn't parse textDocument/completion method: {}", e),
            };

            debug!("got method request: {:#?}", req);

            let response = state.completion(
                req.request.id,
                req.params.text_document_position_params.text_document.uri,
            );
            write_response(writer, response, &req.request.id);
        }
        NotificationType::Unknown => (),
    }
}

fn write_response<W: Write>(
    writer: &mut W,
    msg: impl DeserializeOwned + Serialize,
    request_id: &usize,
) {
    let Ok(response) = encode_message(msg) else {
        error!("Could not encode message for request id: {}", request_id);
        return;
    };
    debug!("sent: {:#}", response);
    if let Err(e) = writeln!(writer, "{}", response) {
        error!(
            "Could not write message to writer for request: {}, with error: {}",
            request_id, e
        )
    };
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

pub fn decode_message(msg: &[u8]) -> Result<(String, &[u8]), String> {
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
    let result = serde_json::from_slice::<BaseMessage>(json_bytes);
    match result {
        Ok(t) => return Ok((t.method, json_bytes)),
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
    use super::{BaseMessage, decode_message, encode_message, get_content_length};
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
        let expected = ("initialize".to_owned(), &b"{\"method\":\"initialize\"}"[..]);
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
