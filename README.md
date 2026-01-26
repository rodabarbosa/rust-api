# Scalar API

This project is a study project for learning Rust. It is a REST API application that uses Scalar for API documentation.

## Description

Scalar API is built with Rust and provides a simple REST API. It includes endpoints for authentication, health checks, and weather data. The API documentation is generated using Scalar, which provides an interactive and user-friendly interface for exploring the API.

## Features

- RESTful API endpoints
- Authentication module
- Health check endpoint
- Weather data endpoint
- Scalar-based API documentation

## Project Structure

```
scalar_api/
├── .env
├── .git/
├── .gitignore
├── Cargo.lock
├── Cargo.toml
├── README.md
├── src/
│   ├── auth/
│   │   └── mod.rs
│   ├── endpoint/
│   │   ├── auth.rs
│   │   ├── health.rs
│   │   ├── mod.rs
│   │   └── weather.rs
│   ├── main.rs
│   └── ui/
│       ├── mod.rs
│       └── scalar.rs
└── target/
    └── ... (build artifacts)
```

## Installation

To run this project, you need to have Rust installed on your system. You can install Rust from [rustup.rs](https://rustup.rs/).

1. Clone the repository:

   ```
   git clone https://github.com/rodabarbosa/rust-api.git
   ```

2. Navigate to the project directory:

   ```
   cd scalar_api
   ```

3. Build the project:

   ```
   cargo build
   ```

4. Run the application:

   ```
   cargo run
   ```

## Usage

Once the application is running, you can access the API endpoints. The Scalar documentation is available at [http://localhost:3000/scalar](http://localhost:3000/scalar) (adjust the port as needed).

### Endpoints

- `GET /health` - Health check
- `POST /auth` - Authentication
- `GET /weather` - Weather data

## Contributing

This is a personal study project, but feel free to fork and experiment.

## License

This project is licensed under the MIT License.
