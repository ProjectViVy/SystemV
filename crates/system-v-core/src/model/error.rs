use std::fmt;

/// Errors that can occur during completion model operations.
#[derive(Debug, Clone)]
pub enum CompletionError {
    HttpError(String),
    JsonError(String),
    UrlError(String),
    RequestError(String),
    ResponseError(String),
    ProviderError(String),
}

impl fmt::Display for CompletionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompletionError::HttpError(e) => write!(f, "HttpError: {e}"),
            CompletionError::JsonError(e) => write!(f, "JsonError: {e}"),
            CompletionError::UrlError(e) => write!(f, "UrlError: {e}"),
            CompletionError::RequestError(e) => write!(f, "RequestError: {e}"),
            CompletionError::ResponseError(e) => write!(f, "ResponseError: {e}"),
            CompletionError::ProviderError(e) => write!(f, "ProviderError: {e}"),
        }
    }
}

impl std::error::Error for CompletionError {}

impl From<serde_json::Error> for CompletionError {
    fn from(e: serde_json::Error) -> Self {
        CompletionError::JsonError(e.to_string())
    }
}
