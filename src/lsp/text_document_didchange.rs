use serde::{Deserialize, Serialize};

use crate::lsp::{Notification, text_document::VersionedTextDocumentIdentifier};

#[derive(Debug, Deserialize, Serialize)]
pub struct TextDocumentDidChangeNotification {
    #[serde(flatten)]
    pub notification: Notification,
    pub params: DidChangeTextDocumentParams,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DidChangeTextDocumentParams {
    pub content_changes: Vec<TextDocumentContentChangeEvent>,
    pub text_document: VersionedTextDocumentIdentifier,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TextDocumentContentChangeEvent {
    pub text: String,
}
