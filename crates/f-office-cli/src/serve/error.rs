//! The errors of the HTTP API of `foffice serve`. Each kind answers with its status code and its
//! message as plain text.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

/// Why the server refused or failed a request, with the message that its response carries.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ServeError {
    /// The request is not well formed, such as a page number that is not a number (400).
    BadRequest(String),
    /// The request carries no valid credential (401).
    Unauthorized(String),
    /// The path is outside the folders that the server may read (403).
    Forbidden(String),
    /// The document, file, folder, revision or annotation does not exist (404).
    NotFound(String),
    /// The request does not fit the document's state, such as an undo with no history (409).
    Conflict(String),
    /// The file is not a DOCX file (415).
    UnsupportedMediaType(String),
    /// The document does not open or lay out (422).
    Unprocessable(String),
    /// The server failed (500).
    Internal(String),
    /// The server has no free place to lay out or draw a document now (503).
    Unavailable(String),
}

impl ServeError {
    /// The status code of the response.
    pub(crate) const fn status(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::UnsupportedMediaType(_) => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Self::Unprocessable(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Unavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
        }
    }

    /// The message of the response.
    pub(crate) fn into_message(self) -> String {
        match self {
            Self::BadRequest(message)
            | Self::Unauthorized(message)
            | Self::Forbidden(message)
            | Self::NotFound(message)
            | Self::Conflict(message)
            | Self::UnsupportedMediaType(message)
            | Self::Unprocessable(message)
            | Self::Internal(message)
            | Self::Unavailable(message) => message,
        }
    }
}

impl IntoResponse for ServeError {
    /// The status code with the message as plain text.
    fn into_response(self) -> Response {
        (self.status(), self.into_message()).into_response()
    }
}
