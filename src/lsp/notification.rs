use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
pub struct Notification {
    #[serde(rename = "jsonrpc")]
    pub rpc: String,
    pub method: String,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub enum NotificationType {
    Initialize,
    #[serde(rename = "textDocument/didOpen")]
    TextDocumentDidOpen,
    #[serde(rename = "textDocument/didChange")]
    TextDocumentDidChange,
    #[serde(rename = "textDocument/hover")]
    TextDocumentHover,
    #[serde(rename = "textDocument/definition")]
    TextDocumentDefinition,
    #[serde(rename = "textDocument/codeAction")]
    TextDocumentCodeAction,
    #[serde(rename = "textDocument/completion")]
    TextDocumentCompletion,
    #[serde(other)]
    Unknown,
}

impl From<String> for NotificationType {
    fn from(value: String) -> Self {
        // Use serde to deserialize from JSON string (with quotes)
        let json_string = format!("\"{}\"", value);
        serde_json::from_str(&json_string).unwrap_or(NotificationType::Unknown)
    }
}

#[cfg(test)]
mod tests {
    use super::NotificationType;

    #[test]
    fn did_open_enum_serialize_correctly() {
        // serde_json wraps json strings in quotes
        let expected = "\"textDocument/didOpen\"";
        let actual = serde_json::to_string(&NotificationType::TextDocumentDidOpen).unwrap();

        assert_eq!(expected, actual);
    }

    #[test]
    fn did_open_enum_deserialize_correctly() {
        let expected = NotificationType::TextDocumentDidOpen;
        let s = "\"textDocument/didOpen\"";
        let actual = serde_json::from_str::<NotificationType>(s).unwrap();

        assert_eq!(expected, actual);
    }

    #[test]
    fn initialize_enum_serialize_correctly() {
        // serde_json wraps json strings in quotes
        let expected = "\"initialize\"";
        let actual = serde_json::to_string(&NotificationType::Initialize).unwrap();

        assert_eq!(expected, actual);
    }

    #[test]
    fn initialize_enum_deserialize_correctly() {
        let expected = NotificationType::Initialize;
        let s = "\"initialize\"";
        let actual = serde_json::from_str::<NotificationType>(s).unwrap();

        assert_eq!(expected, actual);
    }

    #[test]
    fn string_conversion_works() {
        assert_eq!(
            NotificationType::from("initialize".to_string()),
            NotificationType::Initialize
        );
        assert_eq!(
            NotificationType::from("textDocument/didOpen".to_string()),
            NotificationType::TextDocumentDidOpen
        );
        assert_eq!(
            NotificationType::from("unknown_method".to_string()),
            NotificationType::Unknown
        );
    }
}
