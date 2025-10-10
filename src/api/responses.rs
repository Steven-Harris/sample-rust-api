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

use rocket::response::Responder;
use rocket::http::{ContentType, Status};
use rocket::Response;
use std::io::Cursor;

impl<'r, 'o: 'r> Responder<'r, 'o> for ProblemDetails {
    fn respond_to(self, _: &'r rocket::Request<'_>) -> rocket::response::Result<'o> {
        let body = serde_json::to_string(&self).unwrap();
        Response::build()
            .status(Status::new(self.status))
            .header(ContentType::JSON)
            .sized_body(body.len(), Cursor::new(body))
            .ok()
    }
}