use axum::{routing::post, routing::get,Router, Json};
//use serde::Deserialize;
//use shared::User;

//#[derive(Deserialize)]
struct LoginRequest {
    username: String,
    password: String,
}
/*
async fn login(Json(payload): Json<LoginRequest>) -> Json<User> {
    // Placeholder for DB auth
    let user = User {
        id: 1,
        username: payload.username,
        score: 0,
    };
    Json(user)

}*/

async fn home_page() {}
async fn login() -> &'static str {
    "Hello World, !!!!"
}

pub fn user_routes() -> Router {
    Router::new()
        .route("/homepage", get(home_page))
        .route("/login", get(login))
}