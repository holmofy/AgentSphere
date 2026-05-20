use sa_token_core::error::SaTokenError;
use summer_web::error::{KnownWebError, WebError};

pub fn map_sa_token(err: SaTokenError) -> WebError {
    KnownWebError::unauthorized(err.to_string()).into()
}
