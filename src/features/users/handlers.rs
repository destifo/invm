use crate::types::{ApiError, ApiResponse, Message};

pub async fn get_users() -> Result<ApiResponse, ApiError> {
    Ok(ApiResponse::JsonData(vec![Message {
        message: "Estifanos".into(),
    }]))
}
