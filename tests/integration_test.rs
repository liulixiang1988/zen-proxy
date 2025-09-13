use zen_proxy::AppState;
use zen_proxy::config::Config;
use axum::{
    body::Body,
    http::{Request, StatusCode, Method},
};
use tower::ServiceExt;

#[tokio::test]
async fn test_health_check() {
    let config = Config::default();
    let app_state = AppState::new(config);
    
    let app = axum::Router::new()
        .route("/health", axum::routing::get(zen_proxy::handlers::health_check))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_proxy_missing_container_host() {
    let config = Config::default();
    let app_state = AppState::new(config);
    
    let app = axum::Router::new()
        .route("/proxy/{*path}", axum::routing::any(zen_proxy::handlers::proxy_handler))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/proxy/test")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_proxy_with_container_host() {
    let config = Config::default();
    let app_state = AppState::new(config);
    
    let app = axum::Router::new()
        .route("/proxy/{*path}", axum::routing::any(zen_proxy::handlers::proxy_handler))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/proxy/get")
                .header("Container-Host", "https://httpbin.org")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // Should return 200 (successful proxy) or 502 (upstream error)
    assert!(response.status() == StatusCode::OK || response.status() == StatusCode::BAD_GATEWAY);
}

#[tokio::test]
async fn test_proxy_with_query_string() {
    let config = Config::default();
    let app_state = AppState::new(config);
    
    let app = axum::Router::new()
        .route("/proxy/{*path}", axum::routing::any(zen_proxy::handlers::proxy_handler))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/proxy/get?foo=bar&baz=qux")
                .header("Container-Host", "https://httpbin.org")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // Should return 200 (successful proxy) or 502 (upstream error)
    assert!(response.status() == StatusCode::OK || response.status() == StatusCode::BAD_GATEWAY);
}

#[tokio::test]
async fn test_proxy_post_with_body() {
    let config = Config::default();
    let app_state = AppState::new(config);
    
    let app = axum::Router::new()
        .route("/proxy/{*path}", axum::routing::any(zen_proxy::handlers::proxy_handler))
        .with_state(app_state);

    let request_body = serde_json::json!({"message": "test"});
    
    let response = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/proxy/post")
                .header("Container-Host", "https://httpbin.org")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&request_body).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    // Should return 200 (successful proxy) or 502 (upstream error)
    assert!(response.status() == StatusCode::OK || response.status() == StatusCode::BAD_GATEWAY);
}

#[tokio::test]
async fn test_proxy_headers_forwarding() {
    let config = Config::default();
    let app_state = AppState::new(config);
    
    let app = axum::Router::new()
        .route("/proxy/{*path}", axum::routing::any(zen_proxy::handlers::proxy_handler))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/proxy/headers")
                .header("Container-Host", "https://httpbin.org")
                .header("X-Custom-Header", "test-value")
                .header("User-Agent", "test-agent")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // Should return 200 (successful proxy) or 502 (upstream error)
    assert!(response.status() == StatusCode::OK || response.status() == StatusCode::BAD_GATEWAY);
}