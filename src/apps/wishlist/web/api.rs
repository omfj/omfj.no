use axum::Json;
use axum::response::IntoResponse;

use crate::http::error::AppError;
use crate::http::state::SharedState;

pub async fn wishlist(state: SharedState) -> Result<impl IntoResponse, AppError> {
    let wishes = state.wishes.list().await?;
    Ok(Json(wishes))
}
