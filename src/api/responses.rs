use actix_web::{HttpResponse, ResponseError};
use serde::Serialize;
use std::fmt;

/// RFC 7807 Problem Details for HTTP APIs
#[derive(Debug, Serialize)]
pub struct ProblemDetails {
    #[serde(rename = "type")]
    pub problem_type: String,
    pub title: String,
    pub status: u16,
    pub detail: Option<String>,
}

impl ProblemDetails {
    pub fn new(problem_type: String, title: String, status: u16) -> Self {
        Self {
            problem_type,
            title,
            status,
            detail: None,
        }
    }

    pub fn with_detail(mut self, detail: String) -> Self {
        self.detail = Some(detail);
        self
    }

    pub fn bad_request(title: String) -> Self {
        Self::new("general/bad-request".to_string(), title, 400)
    }

    pub fn not_found(title: String) -> Self {
        Self::new("general/not-found".to_string(), title, 404)
    }

    pub fn internal_server_error(title: String) -> Self {
        Self::new("general/internal-server-error".to_string(), title, 500)
    }

}

impl fmt::Display for ProblemDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.status, self.title)
    }
}

impl ResponseError for ProblemDetails {
    fn error_response(&self) -> HttpResponse {
        let status_code = actix_web::http::StatusCode::from_u16(self.status)
            .unwrap_or(actix_web::http::StatusCode::INTERNAL_SERVER_ERROR);
        
        HttpResponse::build(status_code)
            .content_type("application/problem+json")
            .json(self)
    }
}