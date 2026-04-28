use poem::{Request, RequestBody, http::StatusCode};

use crate::jwt::verify_jwt;

pub struct AuthUser {
    pub user_id: String,
}

impl<'a> poem::FromRequest<'a> for AuthUser {
    async fn from_request(req: &'a Request, _: &mut RequestBody) -> poem::Result<Self> {
        let auth_header = req
            .headers()
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| poem::Error::from_status(StatusCode::UNAUTHORIZED))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| poem::Error::from_status(StatusCode::UNAUTHORIZED))?;

        let claims =
            verify_jwt(token).map_err(|_| poem::Error::from_status(StatusCode::UNAUTHORIZED))?;

        Ok(AuthUser { user_id: claims.id })
    }
}
