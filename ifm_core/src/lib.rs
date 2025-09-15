#[cfg(feature = "actix")]
use actix_web::{error, http::StatusCode, HttpResponse};
use serde::Deserialize;

mod facebook;
mod github;
mod google;
mod linkedin;

#[derive(Debug, Deserialize, Clone)]
pub struct OAuthConfig {
    #[cfg(feature = "google")]
    pub google_client_id: Option<String>,
    #[cfg(feature = "google")]
    pub google_client_secret: Option<String>,
    #[cfg(feature = "google")]
    pub google_redirect_uri: Option<String>,

    #[cfg(feature = "github")]
    pub github_client_id: Option<String>,
    #[cfg(feature = "github")]
    pub github_client_secret: Option<String>,
    #[cfg(feature = "github")]
    pub github_redirect_uri: Option<String>,

    #[cfg(feature = "facebook")]
    pub facebook_app_id: Option<String>,
    #[cfg(feature = "facebook")]
    pub facebook_app_secret: Option<String>,

    #[cfg(feature = "linkedin")]
    pub linkedin_client_id: Option<String>,
    #[cfg(feature = "linkedin")]
    pub linkedin_client_secret: Option<String>,
    #[cfg(feature = "linkedin")]
    pub linkedin_redirect_uri: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AuthCode {
    code: String,
    state: Option<String>,
}

pub enum IfmError {
    AuthorizationError(String),
    AccessTokenError(String),
    ResponseError(String),
    TokenParseError(String),
    TokenValidationError(String),
    TokenAttributeError(String),
    UnsupportedProvider(String),
    JsonError(String),
    BadRequest(String),
    DbError(String),
}

impl std::fmt::Display for IfmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IfmError::AuthorizationError(msg) => write!(f, "Authorization Error: {}", msg),
            IfmError::AccessTokenError(msg) => write!(f, "Access Token Error: {}", msg),
            IfmError::ResponseError(msg) => write!(f, "Response Error: {}", msg),
            IfmError::TokenParseError(msg) => write!(f, "Token Parse Error: {}", msg),
            IfmError::TokenValidationError(msg) => write!(f, "Token Validation Error: {}", msg),
            IfmError::TokenAttributeError(msg) => write!(f, "Token Attribute Error: {}", msg),
            IfmError::UnsupportedProvider(msg) => {
                write!(f, "Token unsupported provider Error: {}", msg)
            }
            IfmError::JsonError(msg) => write!(f, "Json Error: {}", msg),
            IfmError::BadRequest(msg) => write!(f, "Bad request Error: {}", msg),
            IfmError::DbError(msg) => write!(f, "DB Error: {}", msg),
        }
    }
}

impl std::fmt::Debug for IfmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // You can simply delegate to the Display implementation for brevity if the Display output is sufficient for Debug.
        // Or you can provide a more detailed, structural debug output.
        // For simple errors like these, delegating is often fine.
        std::fmt::Display::fmt(self, f)
    }
}

// Now, implement the `actix_web::error::ResponseError` trait for your IfmError enum
#[cfg(feature = "actix")]
impl error::ResponseError for IfmError {
    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code())
            .insert_header(actix_web::http::header::ContentType::json())
            .json(serde_json::json!({
                "error": self.to_string(),
                "status": self.status_code().as_u16(),
                "message": format!("An error occurred: {}", self.to_string()) // More user-friendly message
            }))
    }

    fn status_code(&self) -> StatusCode {
        match *self {
            // Map your specific error variants to appropriate HTTP status codes
            IfmError::AuthorizationError(_) => StatusCode::UNAUTHORIZED, // 401
            IfmError::AccessTokenError(_) => StatusCode::UNAUTHORIZED,   // 401
            IfmError::ResponseError(_) => StatusCode::BAD_GATEWAY,
            IfmError::TokenParseError(_)
            | IfmError::TokenValidationError(_)
            | IfmError::TokenAttributeError(_) => StatusCode::BAD_REQUEST, // 400
            IfmError::UnsupportedProvider(_) => StatusCode::NOT_FOUND,
            IfmError::JsonError(_) | IfmError::BadRequest(_) | IfmError::DbError(_) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }
}

#[cfg(feature = "google")]
pub mod google_oauth {
    pub use crate::google::*; // Re-export the google module
}

#[cfg(feature = "github")]
pub mod github_oauth {
    pub use crate::github::*; // Re-export the github module
}

#[cfg(feature = "facebook")]
pub mod facebook_oauth {
    pub use crate::facebook::*; // Re-export the facebook module
}

#[cfg(feature = "linkedin")]
pub mod linkedin_oauth {
    pub use crate::linkedin::*; // Re-export the linkedin module
}
