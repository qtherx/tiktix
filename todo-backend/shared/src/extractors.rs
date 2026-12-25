use actix_web::{FromRequest, HttpRequest, dev::Payload};
use std::future::{Ready, ready};

use crate::errors::{NanoServiceError, NanoServiceErrorStatus};

/// Extracts the `token` HTTP header from incoming Actix requests.
pub struct HeaderToken {
    pub message: String,
}

impl FromRequest for HeaderToken {
    type Error = NanoServiceError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let Some(raw_data) = req.headers().get("token") else {
            return ready(Err(NanoServiceError::new(
                "token not in header under key 'token'",
                NanoServiceErrorStatus::Unauthorized,
            )));
        };

        match raw_data.to_str() {
            Ok(s) => ready(Ok(HeaderToken {
                message: s.to_string(),
            })),
            Err(_) => ready(Err(NanoServiceError::new(
                "token not a valid string",
                NanoServiceErrorStatus::Unauthorized,
            ))),
        }
    }
}
