use std::sync::{Arc, Mutex};

use poem::{
    EndpointExt, IntoResponse, Route, Server, get, handler,
    listener::TcpListener,
    post,
    web::{Data, Json, Path},
};
use store::store::Store;

use crate::{
    inputRequests::{CreateWebsiteInput, UserSignUpInput},
    outputResponse::{CreateWebsiteOutput, UserSignUpResponse},
    routes::{
        user::{user_sign_in, user_sign_up},
        website::{create_website, get_website},
    },
};

pub mod inputRequests;
pub mod jwt;
pub mod middleware;
pub mod outputResponse;
pub mod routes;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    dotenvy::dotenv().ok();

    let s = Arc::new(Mutex::new(Store::new().unwrap()));

    let app = Route::new()
        .at("/api/v1/website/create", post(create_website))
        .at("/api/v1/user/sign-up", post(user_sign_up))
        .at("/api/v1/user/sign-in", post(user_sign_in))
        .at("/api/v1/website/:website_id", get(get_website))
        .data(s);

    Server::new(TcpListener::bind("0.0.0.0:3000"))
        .run(app)
        .await
}
