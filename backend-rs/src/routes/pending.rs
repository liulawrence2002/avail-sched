use crate::error::ApiError;

/// Temporary endpoint body until its service is ported. Replaced slice by slice.
pub async fn not_implemented() -> ApiError {
    ApiError::NotFound("Not implemented in this build yet".into())
}
