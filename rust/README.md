# hello-rust

A simple HTTP Server in Rust that responds with a Hello to any request it gets.
This is a Rust implementation of the original Go hello service.

## Features

- Responds to any HTTP request with a greeting message
- Includes a request counter, hostname, and request details
- Health check endpoints (liveness and readiness)
- Configurable greeting and port via CLI arguments or environment variables

## Run locally

### Using Cargo

To start a local instance:
```bash
cd rust
cargo run -- serve
```

With custom port and greeting:
```bash
cargo run -- serve --port 8000 --greeting "Hi"
```

Using environment variables:
```bash
PORT=8000 GREETING="Hi" cargo run -- serve
```

### Test the client

```bash
cargo run -- get --port 80
```

## Docker

Build the Docker image:
```bash
cd rust
docker build -t hello-rust:latest .
```

Run the container:
```bash
docker run -p 10080:80 -p 10880:8080 hello-rust:latest
```

With custom greeting:
```bash
docker run -p 10080:80 -p 10880:8080 -e GREETING='Hi' hello-rust:latest
```

## Endpoints

### Main Server (port 80)
- Any path: Returns greeting with counter and request info

### Health Check Server (port 8080)
- `/alive`: Liveness check endpoint
- `/ready`: Readiness check endpoint
- `/toggleAlive`: Toggle liveness status
- `/toggleReady`: Toggle readiness status

## CLI Commands

```bash
# Start the server
hello-rust serve [--port PORT] [--greeting GREETING]

# Get a response from the server
hello-rust get [--port PORT]
```

## Environment Variables

- `PORT`: Server port (default: 80)
- `GREETING`: Greeting text (default: "Hello")
- `RUST_LOG`: Log level (e.g., "info", "debug")

## License

Licensed under the Apache License, Version 2.0
