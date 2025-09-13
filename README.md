# Easy Server

A lightweight HTTP proxy server built with Rust and Axum framework.

## Features

- **HTTP Proxy**: Forward requests to any target server
- **Query String Support**: Full query parameter forwarding
- **Header Management**: Forward all headers except Container-Host
- **Request Body Forwarding**: Support for all HTTP methods (GET, POST, PUT, DELETE, etc.)
- **Health Check**: Built-in health monitoring
- **CORS Support**: Cross-origin resource sharing enabled
- **Request Tracing**: Detailed request/response logging
- **Configuration Management**: Environment-based configuration

## Quick Start

### Prerequisites

Choose one of the following options:

#### Option 1: Local Development
- Rust 1.70+ (install from [rustup.rs](https://rustup.rs/))
- Cargo (comes with Rust)

#### Option 2: Docker
- Docker 20.10+
- Docker Compose 2.0+

### Installation

#### Local Development

1. Clone or download this project
2. Navigate to the project directory:
   ```bash
   cd zen-proxy
   ```

3. Build and run the server:
   ```bash
   cargo run
   ```

The server will start on `http://localhost:3000` by default.

#### Docker

1. Clone or download this project
2. Navigate to the project directory:
   ```bash
   cd zen-proxy
   ```

3. Build and run with Docker:
   ```bash
   # Build and run the container
   docker-compose up --build
   
   # Or run in detached mode
   docker-compose up -d --build
   ```

4. For development with hot reload:
   ```bash
   docker-compose -f docker-compose.dev.yml up --build
   ```

The server will start on `http://localhost:3000` by default.

### Configuration

You can configure the server using environment variables:

- `PORT`: Server port (default: 3000)
- `HOST`: Server host (default: 0.0.0.0)
- `LOG_LEVEL`: Log level (default: info)

#### Local Development

Example:
```bash
PORT=8080 LOG_LEVEL=debug cargo run
```

Or create a `.env` file:
```env
PORT=8080
HOST=127.0.0.1
LOG_LEVEL=debug
```

#### Docker Configuration

You can configure the Docker container using environment variables in `docker-compose.yml`:

```yaml
environment:
  - RUST_LOG=info
  - PORT=3000
  - HOST=0.0.0.0
  - LOG_LEVEL=info
```

Or create a `.env` file in the project root:
```env
RUST_LOG=info
PORT=3000
HOST=0.0.0.0
LOG_LEVEL=info
```

## API Endpoints

### Health Check
- `GET /` - Basic health check
- `GET /health` - Health check with timestamp

### Proxy
- `ANY /proxy/{*path}` - Proxy requests to Container-Host

## Usage

### Basic Proxy Request

```bash
curl -X GET "http://localhost:3000/proxy/get" \
  -H "Container-Host: https://httpbin.org"
```

### Proxy with Query String

```bash
curl -X GET "http://localhost:3000/proxy/get?foo=bar&baz=qux" \
  -H "Container-Host: https://httpbin.org"
```

### POST Request with Body

```bash
curl -X POST "http://localhost:3000/proxy/post" \
  -H "Container-Host: https://httpbin.org" \
  -H "Content-Type: application/json" \
  -d '{"message": "Hello, World!"}'
```

### Health Check

```bash
curl http://localhost:3000/health
```

## How It Works

1. **Request Reception**: The server receives HTTP requests at `/proxy/{*path}`
2. **Header Validation**: Checks for the required `Container-Host` header
3. **URL Construction**: Builds target URL: `{Container-Host}/{path}?{query_string}`
4. **Request Forwarding**: Forwards the request with all headers (except Container-Host) and body
5. **Response Relay**: Returns the upstream response exactly as received

## Error Handling

- **400 Bad Request**: Missing `Container-Host` header
- **502 Bad Gateway**: Upstream server error or connection failure
- **500 Internal Server Error**: Server-side processing error

## Docker Support

### Docker Commands

```bash
# Build the Docker image
docker build -t zen-proxy .

# Run the container
docker run -p 3000:3000 zen-proxy

# Run with environment variables
docker run -p 3000:3000 -e RUST_LOG=debug zen-proxy

# Run in detached mode
docker run -d -p 3000:3000 --name zen-proxy zen-proxy
```

### Docker Compose

```bash
# Start all services
docker-compose up

# Start in detached mode
docker-compose up -d

# Start with production nginx
docker-compose --profile production up

# Start development environment
docker-compose -f docker-compose.dev.yml up

# Stop all services
docker-compose down

# Rebuild and start
docker-compose up --build

# View logs
docker-compose logs -f zen-proxy
```

### Docker Features

- **Multi-stage build**: Optimized image size
- **Non-root user**: Enhanced security
- **Health checks**: Container health monitoring
- **Nginx reverse proxy**: Production-ready setup
- **Rate limiting**: API protection
- **Security headers**: Enhanced security

## Development

### Running in Development Mode

#### Local Development

```bash
# Run with debug logging
RUST_LOG=debug cargo run

# Run with hot reload (requires cargo-watch)
cargo install cargo-watch
cargo watch -x run
```

#### Docker Development

```bash
# Run with Docker Compose (development)
docker-compose -f docker-compose.dev.yml up --build

# Run with volume mounting for hot reload
docker run -v $(pwd)/src:/app/src -p 3000:3000 zen-proxy
```

### Building for Production

#### Local Build

```bash
# Build optimized release
cargo build --release

# Run the release binary
./target/release/zen-proxy
```

#### Docker Build

```bash
# Build production image
docker build -t zen-proxy:latest .

# Run production container
docker run -p 3000:3000 zen-proxy:latest

# Build and run with Docker Compose
docker-compose --profile production up --build
```

### Testing

```bash
# Run tests locally
cargo test

# Run tests with output
cargo test -- --nocapture

# Run tests in Docker
docker run --rm zen-proxy cargo test
```

## Project Structure

```
zen-proxy/
├── Cargo.toml              # Project dependencies and metadata
├── Cargo.lock              # Dependency lock file
├── README.md               # This file
├── .gitignore              # Git ignore rules
├── .dockerignore           # Docker ignore rules
├── Dockerfile              # Docker image definition
├── docker-compose.yml      # Production Docker Compose
├── docker-compose.dev.yml  # Development Docker Compose
├── nginx.conf              # Nginx reverse proxy configuration
└── src/
    ├── main.rs             # Application entry point
    ├── lib.rs              # Library root and shared types
    ├── config.rs           # Configuration management
    └── handlers.rs         # HTTP route handlers
```

## Dependencies

- **axum**: Modern web framework for Rust
- **tokio**: Async runtime
- **reqwest**: HTTP client for proxying requests
- **serde**: Serialization/deserialization
- **tracing**: Structured logging
- **tower-http**: HTTP middleware (CORS, tracing)
- **config**: Configuration management
- **anyhow**: Error handling
- **urlencoding**: URL encoding/decoding
- **chrono**: Date/time handling

## License

This project is open source and available under the MIT License.