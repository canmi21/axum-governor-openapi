/* src/main.rs */

mod router;

use axum_governor::GovernorLayer;
use lazy_limit::{Duration, RuleConfig, init_rate_limiter};
use real::RealIpLayer;
use std::net::SocketAddr;
use tower::ServiceBuilder;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    // 1. Initialize the Rate Limiter (lazy-limit)
    // This macro must be called before the server starts.
    init_rate_limiter!(
        // Global rule: Allow 5 requests per second by default
        default: RuleConfig::new(Duration::seconds(1), 5),
        // Route-specific rules
        routes: [
            // Note: The path must match exactly what axum sees.
            // Strict limit: 1 request every 10 seconds for /hello
            ("/hello", RuleConfig::new(Duration::seconds(10), 1))
        ]
    )
    .await;

    println!("Rate limiter initialized.");

    // 2. Create the application router
    let app = router::create_router()
        // 3. Apply Layers
        .layer(
            ServiceBuilder::new()
                // RealIpLayer: Extracts IP from X-Forwarded-For, etc.
                .layer(RealIpLayer::default())
                // GovernorLayer: The rate limiter middleware
                .layer(GovernorLayer::default()),
        );

    // 4. Start the server
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Server running on http://{}", addr);
    println!("Swagger UI available at http://{}/swagger-ui", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    axum::serve(
        listener,
        // connect_info is needed for RealIpLayer to fallback to socket address
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}
