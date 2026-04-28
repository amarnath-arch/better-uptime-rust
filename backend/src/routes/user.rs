use std::sync::{Arc, Mutex};

use poem::{
    Error, Result, handler,
    http::StatusCode,
    web::{Data, Json},
};
use store::store::Store;

use crate::jwt::create_jwt;
use crate::{inputRequests::UserSignUpInput, outputResponse::UserSignUpResponse};

#[handler]
pub fn user_sign_up(
    Data(st): Data<&Arc<Mutex<Store>>>,
    Json(user_signup_body): Json<UserSignUpInput>,
) -> Result<Json<UserSignUpResponse>> {
    let mut s = st.lock().unwrap();

    let user_id = s
        .sign_up(user_signup_body.email, user_signup_body.password)
        .map_err(|e| Error::from_string(e.to_string(), StatusCode::BAD_REQUEST))?;

    let token = create_jwt(&user_id)
        .map_err(|e| Error::from_string(e.to_string(), StatusCode::BAD_REQUEST))?;

    return Ok(Json(UserSignUpResponse {
        message: String::from("Signed Up successfully"),
        id: user_id.to_string(),
        token: format!("Bearer {token}"),
    }));
}

#[handler]
pub fn user_sign_in(
    Data(st): Data<&Arc<Mutex<Store>>>,
    Json(user_signup_body): Json<UserSignUpInput>,
) -> Result<Json<UserSignUpResponse>> {
    let mut s = st.lock().unwrap();

    let user_id: String = s
        .sign_in(user_signup_body.email, user_signup_body.password)
        .map_err(|e| Error::from_string(e.to_string(), StatusCode::BAD_REQUEST))?;

    let token = create_jwt(&user_id)
        .map_err(|e| Error::from_string(e.to_string(), StatusCode::BAD_REQUEST))?;

    Ok(Json(UserSignUpResponse {
        message: String::from("signed In successfully"),
        id: user_id,
        token: format!("Bearer {token}"),
    }))
}
