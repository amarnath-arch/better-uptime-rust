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
