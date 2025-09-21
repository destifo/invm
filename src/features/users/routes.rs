use axum::{routing::get, Router};

use crate::features::users::handlers::get_users;

pub fn user_router() -> Router {
    Router::new().route("/users", get(get_users))
}
