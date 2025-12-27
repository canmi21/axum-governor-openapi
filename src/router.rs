/* src/router.rs */

use axum::{Json, response::IntoResponse};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

// Define a request/response schema
#[derive(Serialize, Deserialize, ToSchema, Clone)]
pub struct HelloResponse {
    message: String,
}

// Define the handler with OpenAPI macros
#[utoipa::path(
    get,
    path = "/hello",
    responses(
        (status = 200, description = "Success response", body = HelloResponse),
        (status = 429, description = "Too Many Requests")
    )
)]
async fn hello_handler() -> impl IntoResponse {
    Json(HelloResponse {
        message: "Hello from a rate-limited endpoint!".to_string(),
    })
}

// Function to create the router
pub fn create_router() -> axum::Router {
    let (router, api) = OpenApiRouter::new()
        .routes(routes!(hello_handler))
        .split_for_parts();

    // Merge Swagger UI
    router
        .merge(utoipa_swagger_ui::SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", api))
}
