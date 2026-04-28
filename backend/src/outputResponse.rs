use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct CreateWebsiteOutput {
    pub message: String,
    pub id: String,
}

#[derive(Serialize, Deserialize)]
pub struct UserSignUpResponse {
    pub message: String,
    pub id: String,
    pub token: String,
}

#[derive(Serialize, Deserialize)]
pub struct GetWebsiteResponse {
    pub id: i32,
    pub url: String,
    pub user_id: String,
}
