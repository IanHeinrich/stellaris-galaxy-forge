//! Every way the server says no.

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::http::header::RETRY_AFTER;
use axum::response::{IntoResponse, Response};
use serde_json::json;

/// `retry_after` is in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal {
    ClientAddress,
    Invalid,
    Blank,
    TooLarge,
    /// Unknown and expired look the same, because the app does the same about both.
    Ticket,
    CheckNeeded,
    NoReport,
    ReportClosed,
    AlreadySent,
    TooManyTries,
    FileTooLarge,
    /// No files now, from this connection or from anyone. Text is still taken.
    FilesFull {
        retry_after: u64,
    },
    /// Over a limit for this connection.
    TooManyRequests {
        retry_after: u64,
    },
    /// Over the hourly limit for everyone.
    TooManyThisHour {
        retry_after: u64,
    },
    /// Over the daily limit for everyone.
    TooManyToday {
        retry_after: u64,
    },
    Busy {
        retry_after: u64,
    },
    Closed,
    Timeout,
    NotFound,
    MethodNotAllowed,
    Server,
}

impl Refusal {
    fn status(self) -> StatusCode {
        match self {
            Self::ClientAddress | Self::Invalid | Self::Blank => StatusCode::BAD_REQUEST,
            Self::Ticket => StatusCode::UNAUTHORIZED,
            Self::CheckNeeded => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::Timeout => StatusCode::REQUEST_TIMEOUT,
            Self::NoReport | Self::ReportClosed | Self::AlreadySent => StatusCode::CONFLICT,
            Self::TooLarge | Self::FileTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::TooManyTries
            | Self::TooManyRequests { .. }
            | Self::TooManyThisHour { .. }
            | Self::TooManyToday { .. } => StatusCode::TOO_MANY_REQUESTS,
            Self::FilesFull { .. } | Self::Busy { .. } | Self::Closed => {
                StatusCode::SERVICE_UNAVAILABLE
            }
            Self::Server => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn code(self) -> &'static str {
        match self {
            Self::ClientAddress => "client_address",
            Self::Invalid => "invalid",
            Self::Blank => "blank",
            Self::TooLarge => "too_large",
            Self::Ticket => "ticket",
            Self::CheckNeeded => "check_needed",
            Self::NoReport => "no_report",
            Self::ReportClosed => "report_closed",
            Self::AlreadySent => "already_sent",
            Self::TooManyTries => "too_many_tries",
            Self::FileTooLarge => "file_too_large",
            Self::FilesFull { .. } => "files_full",
            Self::TooManyRequests { .. } => "too_many_requests",
            Self::TooManyThisHour { .. } => "too_many_this_hour",
            Self::TooManyToday { .. } => "too_many_today",
            Self::Busy { .. } => "busy",
            Self::Closed => "closed",
            Self::Timeout => "timeout",
            Self::NotFound => "not_found",
            Self::MethodNotAllowed => "method_not_allowed",
            Self::Server => "server_error",
        }
    }

    fn retry_after(self) -> Option<u64> {
        match self {
            Self::FilesFull { retry_after }
            | Self::TooManyRequests { retry_after }
            | Self::TooManyThisHour { retry_after }
            | Self::TooManyToday { retry_after }
            | Self::Busy { retry_after } => Some(retry_after),
            _ => None,
        }
    }
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        match self.retry_after() {
            None => (self.status(), Json(json!({ "error": self.code() }))).into_response(),
            Some(seconds) => (
                self.status(),
                [(RETRY_AFTER, seconds.to_string())],
                Json(json!({ "error": self.code(), "retry_after": seconds })),
            )
                .into_response(),
        }
    }
}

impl From<JsonRejection> for Refusal {
    fn from(rejection: JsonRejection) -> Self {
        match rejection.status() {
            StatusCode::PAYLOAD_TOO_LARGE => Self::TooLarge,
            _ => Self::Invalid,
        }
    }
}
