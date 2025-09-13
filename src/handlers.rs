use axum::{
    extract::{Path, Query},
    http::{StatusCode, HeaderMap, Method},
    response::{Response, Json},
    body::Body,
};
use serde_json::{json, Value};

/// Health check endpoint
/// 
/// Returns a JSON response indicating the service is healthy with current timestamp.
/// This endpoint is used for monitoring and load balancer health checks.
/// 
/// # Returns
/// 
/// A JSON object containing:
/// - `status`: Always "healthy"
/// - `service`: Service name "zen-proxy"
/// - `timestamp`: Current UTC timestamp in RFC3339 format
pub async fn health_check() -> Json<Value> {
    Json(json!({
        "status": "healthy",
        "service": "zen-proxy",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

/// Proxy handler - forwards requests to Container-Host
/// 
/// This handler acts as an HTTP proxy, forwarding incoming requests to a target server
/// specified in the `Container-Host` header. It preserves the original request method,
/// headers (except Container-Host), body, and query parameters.
/// 
/// # Arguments
/// 
/// * `path` - The path portion of the request (everything after `/proxy/`)
/// * `query_params` - Query string parameters as key-value pairs
/// * `method` - HTTP method (GET, POST, PUT, DELETE, etc.)
/// * `headers` - Request headers (Container-Host is required and will be filtered out)
/// * `body` - Request body (for POST, PUT, etc.)
/// 
/// # Returns
/// 
/// * `Ok(Response<Body>)` - Successfully proxied response from target server
/// * `Err(StatusCode)` - Error status code:
///   - `400 BAD_REQUEST` - Missing or invalid Container-Host header
///   - `502 BAD_GATEWAY` - Target server error or network failure
///   - `500 INTERNAL_SERVER_ERROR` - Server-side processing error
/// 
/// # Example
/// 
/// ```bash
/// curl -X GET "http://localhost:3000/proxy/api/users?page=1" \
///   -H "Container-Host: https://api.example.com"
/// ```
/// 
/// This will forward the request to: `https://api.example.com/api/users?page=1`
pub async fn proxy_handler(
    Path(path): Path<String>,
    Query(query_params): Query<Vec<(String, String)>>,
    method: Method,
    headers: HeaderMap,
    body: Body,
) -> Result<Response<Body>, StatusCode> {
    // Validate that Container-Host header is present and valid
    let container_host = headers
        .get("Container-Host")
        .ok_or(StatusCode::BAD_REQUEST)?
        .to_str()
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    // Construct the target URL by combining Container-Host with the path
    let mut target_url = format!("{}/{}", container_host.trim_end_matches('/'), path);
    
    // Append query string parameters if present
    if !query_params.is_empty() {
        let query_string = query_params
            .iter()
            .map(|(key, value)| format!("{}={}", urlencoding::encode(key), urlencoding::encode(value)))
            .collect::<Vec<_>>()
            .join("&");
        target_url.push('?');
        target_url.push_str(&query_string);
    }

    // Create new headers, excluding the Container-Host header to prevent infinite loops
    let mut new_headers = HeaderMap::new();
    for (key, value) in headers.iter() {
        if key.as_str().to_lowercase() != "container-host" {
            new_headers.insert(key, value.clone());
        }
    }

    // Initialize HTTP client for making the proxied request
    let client = reqwest::Client::new();

    // Build the request with the target URL and filtered headers
    let mut request_builder = client
        .request(method, &target_url)
        .headers(new_headers);

    // Add request body if present (for POST, PUT, PATCH, etc.)
    let body_bytes = axum::body::to_bytes(body, usize::MAX).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    if !body_bytes.is_empty() {
        request_builder = request_builder.body(body_bytes);
    }

    // Execute the proxied request
    let response = request_builder.send().await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    // Extract response components for reconstruction
    let status = response.status();
    let response_headers = response.headers().clone();
    let response_body = response.bytes().await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    // Rebuild the response with the same status and headers from the target server
    let mut response_builder = Response::builder().status(status);
    
    // Copy all response headers from the target server
    for (key, value) in response_headers.iter() {
        response_builder = response_builder.header(key, value);
    }

    let response = response_builder
        .body(Body::from(response_body))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{HeaderMap, HeaderValue, Method, StatusCode},
    };

    /// Test health check endpoint returns correct JSON structure
    #[tokio::test]
    async fn test_health_check_response() {
        let response = health_check().await;
        let body = response.0;
        
        assert_eq!(body["status"], "healthy");
        assert_eq!(body["service"], "zen-proxy");
        assert!(body["timestamp"].is_string());
    }

    /// Test proxy handler returns 400 when Container-Host header is missing
    #[tokio::test]
    async fn test_proxy_missing_container_host() {
        let headers = HeaderMap::new();
        let query_params = Vec::new();
        let method = Method::GET;
        let body = Body::empty();

        let result = proxy_handler(
            Path("test".to_string()),
            Query(query_params),
            method,
            headers,
            body,
        ).await;

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), StatusCode::BAD_REQUEST);
    }

    /// Test proxy handler returns 400 when Container-Host header contains invalid UTF-8
    #[tokio::test]
    async fn test_proxy_invalid_container_host() {
        let mut headers = HeaderMap::new();
        headers.insert("Container-Host", HeaderValue::from_bytes(b"\xff").unwrap());
        let query_params = Vec::new();
        let method = Method::GET;
        let body = Body::empty();

        let result = proxy_handler(
            Path("test".to_string()),
            Query(query_params),
            method,
            headers,
            body,
        ).await;

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), StatusCode::BAD_REQUEST);
    }

    /// Test proxy handler URL construction with query parameters
    /// Uses a non-existent domain to ensure network error (502) rather than validation error (400)
    #[tokio::test]
    async fn test_proxy_url_construction() {
        let mut headers = HeaderMap::new();
        headers.insert("Container-Host", "https://nonexistent-domain-12345.invalid".parse().unwrap());
        let query_params = vec![
            ("foo".to_string(), "bar".to_string()),
            ("baz".to_string(), "qux".to_string()),
        ];
        let method = Method::GET;
        let body = Body::empty();

        // This test will fail with BAD_GATEWAY because the domain doesn't exist
        let result = proxy_handler(
            Path("test/path".to_string()),
            Query(query_params),
            method,
            headers,
            body,
        ).await;

        // Should fail with BAD_GATEWAY due to network error, not BAD_REQUEST
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), StatusCode::BAD_GATEWAY);
    }

    /// Test proxy handler header filtering (Container-Host should be excluded)
    /// Uses a non-existent domain to ensure network error (502) rather than validation error (400)
    #[tokio::test]
    async fn test_proxy_headers_filtering() {
        let mut headers = HeaderMap::new();
        headers.insert("Container-Host", "https://nonexistent-domain-12345.invalid".parse().unwrap());
        headers.insert("X-Custom-Header", "test-value".parse().unwrap());
        headers.insert("User-Agent", "test-agent".parse().unwrap());
        let query_params = Vec::new();
        let method = Method::GET;
        let body = Body::empty();

        let result = proxy_handler(
            Path("test".to_string()),
            Query(query_params),
            method,
            headers,
            body,
        ).await;

        // Should fail with BAD_GATEWAY due to network error, not BAD_REQUEST
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), StatusCode::BAD_GATEWAY);
    }

    /// Test proxy handler with empty query parameters
    /// Uses a non-existent domain to ensure network error (502) rather than validation error (400)
    #[tokio::test]
    async fn test_proxy_with_empty_query() {
        let mut headers = HeaderMap::new();
        headers.insert("Container-Host", "https://nonexistent-domain-12345.invalid".parse().unwrap());
        let query_params = Vec::new();
        let method = Method::GET;
        let body = Body::empty();

        let result = proxy_handler(
            Path("test".to_string()),
            Query(query_params),
            method,
            headers,
            body,
        ).await;

        // Should fail with BAD_GATEWAY due to network error, not BAD_REQUEST
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), StatusCode::BAD_GATEWAY);
    }

    /// Test proxy handler with request body (POST method)
    /// Uses a non-existent domain to ensure network error (502) rather than validation error (400)
    #[tokio::test]
    async fn test_proxy_with_body() {
        let mut headers = HeaderMap::new();
        headers.insert("Container-Host", "https://nonexistent-domain-12345.invalid".parse().unwrap());
        headers.insert("Content-Type", "application/json".parse().unwrap());
        let query_params = Vec::new();
        let method = Method::POST;
        let body = Body::from(r#"{"test": "data"}"#);

        let result = proxy_handler(
            Path("test".to_string()),
            Query(query_params),
            method,
            headers,
            body,
        ).await;

        // Should fail with BAD_GATEWAY due to network error, not BAD_REQUEST
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), StatusCode::BAD_GATEWAY);
    }
}
