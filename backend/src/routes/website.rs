use std::sync::{Arc, Mutex};

use poem::{
    Error, Result, handler,
    http::StatusCode,
    web::{Data, Json, Path},
};
use store::store::Store;

use crate::{
    inputRequests::CreateWebsiteInput,
    middleware::AuthUser,
    outputResponse::{CreateWebsiteOutput, GetWebsiteResponse},
};

#[handler]
pub fn create_website(
    auth: AuthUser,
    Data(st): Data<&Arc<Mutex<Store>>>,
    Json(req_data): Json<CreateWebsiteInput>,
) -> Result<Json<CreateWebsiteOutput>> {
    let mut s = st.lock().unwrap();

    let url = req_data.url;

    let website_id = s
        .create_website(url, auth.user_id)
        .map_err(|e| Error::from_string(e.to_string(), StatusCode::BAD_REQUEST))?;

    Ok(Json(CreateWebsiteOutput {
        message: "website created successfully".to_string(),
        id: website_id.to_string(),
    }))
}

#[handler]
pub fn get_website(
    _auth: AuthUser,
    Data(st): Data<&Arc<Mutex<Store>>>,
    Path(website_id): Path<String>,
) -> Result<Json<GetWebsiteResponse>> {
    let mut s = st.lock().unwrap();

    let res = s
        .get_website(
            website_id
                .parse()
                .map_err(|_| Error::from_string("Invalid number", StatusCode::BAD_REQUEST))?,
        )
        .map_err(|e| Error::from_string(e.to_string(), StatusCode::BAD_REQUEST))?;

    Ok(Json(GetWebsiteResponse {
        user_id: res.user_id,
        id: res.id,
        url: res.url,
    }))
}
