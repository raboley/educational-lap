use serde::{Deserialize, Serialize};

use crate::lsp::text_document::TextDocumentItem;

#[derive(Deserialize, Serialize, Debug)]
pub struct TextDocumentDidOpenNotification {
    #[serde(flatten)]
    pub notification: super::Notification,
    pub params: TextDocumentDidOpenRequestParams,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TextDocumentDidOpenRequestParams {
    pub text_document: TextDocumentItem,
}
