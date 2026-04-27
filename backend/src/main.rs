use core::panic;

use poem::{
    IntoResponse, Route, Server, get, handler,
    listener::TcpListener,
    post,
    web::{Data, Json, Path},
};
use store::store::Store;

use crate::{
    inputRequests::{CreateWebsiteInput, UserSignUpInput},
    outputResponse::{CreateWebsiteOutput, UserSignUpResponse},
};

pub mod inputRequests;
pub mod outputResponse;

#[handler] // this is the macro 
fn hello(Path(name): Path<String>) -> String {
    format!("hello: {}", name)
}

#[handler]
fn create_website(Json(req_data): Json<CreateWebsiteInput>) -> Json<CreateWebsiteOutput> {
    // extract the url

    // let s =
    let s = Store::new();

    let response = CreateWebsiteOutput {
        message: "website created successfully".to_string(),
        id: "1".to_string(),
    };

    Json(response)

    //
}

#[handler]
fn user_sign_up(
    Json(user_signup_body): Json<UserSignUpInput>,
) -> Result<Json<UserSignUpResponse>, Err> {
    // first get the data
    // just create the user
    let s = Store::new();
    match s {
        Ok(mut st) => {
            let response = st.sign_up(user_signup_body.email, user_signup_body.password)?;
            return Ok(Json(UserSignUpResponse {
                message: String::from("signed UP successfully"),
                id: response.id,
                token: response.token,
            }));
        }
        Err(error) => Err(error),
    }
}

#[handler]
fn user_sign_in(
    Json(user_signup_body): Json<UserSignUpInput>,
) -> Result<Json<UserSignUpResponse>, Err> {
    let s = Store::new();
    match s {
        Ok(mut st) => {
            let response = st.sign_in(user_signup_body.email, user_signup_body.password)?;
            return Ok(Json(UserSignUpResponse {
                message: String::from("signed In successfully"),
                id: response.id,
                token: response.token,
            }));
        }
        Err(error) => Err(error),
    }
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Route::new()
        .at("/hello/:name", get(hello))
        .at("/api/v1/website/create", post(create_website))
        .at("/api/v1/user/sign-up", post(user_sign_up))
        .at("/api/v1/user/sign-in", post(user_sign_in));
    Server::new(TcpListener::bind("0.0.0.0:3000"))
        .run(app)
        .await
}
