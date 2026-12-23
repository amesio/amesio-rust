// Copyright (c) Amesio <support@amesio.com>

//! Typed error types for the Amesio API.

use thiserror::Error;

/// Base error for all Amesio API errors.
#[derive(Debug, Error)]
pub enum AmesioError {
    /// Raised when the request input is invalid (400).
    #[error("ValidationError [{status_code}]: {message}")]
    Validation {
        message: String,
        status_code: u16,
        body: Option<serde_json::Value>,
    },

    /// Raised when authentication fails (401).
    #[error("UnauthorizedError [{status_code}]: {message}")]
    Unauthorized {
        message: String,
        status_code: u16,
        body: Option<serde_json::Value>,
    },

    /// Raised when the user lacks permission (403).
    #[error("ForbiddenError [{status_code}]: {message}")]
    Forbidden {
        message: String,
        status_code: u16,
        body: Option<serde_json::Value>,
    },

    /// Raised when the resource is not found (404).
    #[error("NotFoundError [{status_code}]: {message}")]
    NotFound {
        message: String,
        status_code: u16,
        body: Option<serde_json::Value>,
    },

    /// Raised when a resource conflict occurs (409).
    #[error("ConflictError [{status_code}]: {message}")]
    Conflict {
        message: String,
        status_code: u16,
        body: Option<serde_json::Value>,
    },

    /// Raised when the rate limit is exceeded (429).
    #[error("RateLimitError [{status_code}]: {message}")]
    RateLimit {
        message: String,
        status_code: u16,
        body: Option<serde_json::Value>,
    },

    /// Raised when the server encounters an error (5xx).
    #[error("ServerError [{status_code}]: {message}")]
    Server {
        message: String,
        status_code: u16,
        body: Option<serde_json::Value>,
    },

    /// Generic API error for unhandled status codes.
    #[error("AmesioError [{status_code}]: {message}")]
    Unknown {
        message: String,
        status_code: u16,
        body: Option<serde_json::Value>,
    },

    /// Network or transport error.
    #[error("NetworkError: {0}")]
    Network(#[from] reqwest::Error),

    /// Raised before any request when the options given are invalid, such as
    /// both `api_key` and `access_token` in one `ClientOptions` or
    /// `RequestOptions`.
    #[error("InvalidOptions: {0}")]
    InvalidOptions(String),
}

impl AmesioError {
    /// Create a typed error from an HTTP status code.
    pub fn from_status(status_code: u16, message: String, body: Option<serde_json::Value>) -> Self {
        match status_code {
            400 => AmesioError::Validation { message, status_code, body },
            401 => AmesioError::Unauthorized { message, status_code, body },
            403 => AmesioError::Forbidden { message, status_code, body },
            404 => AmesioError::NotFound { message, status_code, body },
            409 => AmesioError::Conflict { message, status_code, body },
            429 => AmesioError::RateLimit { message, status_code, body },
            500..=599 => AmesioError::Server { message, status_code, body },
            _ => AmesioError::Unknown { message, status_code, body },
        }
    }

    /// Check if this error is retryable.
    pub fn is_retryable(&self) -> bool {
        match self {
            AmesioError::RateLimit { .. } => true,
            AmesioError::Server { .. } => true,
            AmesioError::Network(_) => true,
            _ => false,
        }
    }
}
