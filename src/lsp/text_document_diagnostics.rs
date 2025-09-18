use serde::{Deserialize, Serialize};

use crate::lsp::{
    Notification,
    text_document::{Range, TextDocumentIdentifier},
};

#[derive(Serialize, Deserialize, Debug)]
pub struct PublishDiagnosticsNotification {
    #[serde(flatten)]
    pub notification: Notification,
    pub params: PublishDiagnosticsParams,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PublishDiagnosticsParams {
    pub uri: String,
    pub diagnostics: Vec<Diagnostics>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Diagnostics {
    pub range: Range,
    pub severity: usize,
    pub source: String,
    pub message: String,
}
