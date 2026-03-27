# Production-Grade Axum REST API Starter Kit

A robust, secure, and modular boilerplate for building production-ready REST APIs with Rust and the Axum framework.

## Features

- **Authentication & Security**:
  - JWT Access & Refresh Token rotation (HTTP-only cookies for refresh).
  - Argon2id password hashing.
  - Rate limiting on auth endpoints using `tower-governor`.
  - Role-Based Access Control (RBAC) middleware.
- **User System**:
  - Registration with email verification token logic.
  - Login/Logout flow.
  - Password reset flow (Request -> Token -> Update).
- **Database**:
  - PostgreSQL with `sqlx` (No ORM, compile-time checked queries).
  - Automatic migrations on startup.
- **Infrastructure**:
  - Multi-stage Dockerfile with `cargo-chef` for sub-minute build times.
  - Docker Compose for local development (API + PostgreSQL).
- **Dev Experience**:
  - Centralized error handling.
  - Typed environment configuration.
  - Structured logging with `tracing`.

## Project Structure

```text
src/
├── config/      # Configuration loading
├── handlers/    # Business logic (Auth, User)
├── middleware/  # Auth, RBAC, Rate Limiting
├── models/      # DB models and DTOs
├── routes/      # API route definitions
├── utils/       # JWT, Password hashing
├── error.rs     # Centralized error types
├── db.rs        # Database connection pool
└── main.rs      # Application entry point
```

## Quick Start

### 1. Requirements
- Rust (latest stable)
- Docker & Docker Compose
- `sqlx-cli` (optional, for manual migrations)

### 2. Setup
Clone the repo and copy the environment variables:
```bash
cp .env.example .env
```

### 3. Run with Docker Compose
The easiest way to get started is using Docker Compose:
```bash
docker-compose up --build
```
The API will be available at `http://localhost:8080`.

### 4. Local Development
If you have PostgreSQL running locally:
1. Update `DATABASE_URL` in `.env`.
2. Run migrations: `cargo sqlx migrate run`
3. Start the server: `cargo run`

## API Endpoints

### Auth
- `POST /auth/register`: Create a new user.
- `POST /auth/login`: Login and receive access token + refresh cookie.
- `POST /auth/logout`: Revoke refresh token and clear cookie.
- `POST /auth/refresh`: Get new access token using refresh cookie.

### User
- `GET /users/me`: Get current user profile (Requires Auth).
- `GET /users/verify?token=...`: Verify email.
- `POST /users/password-reset`: Request reset token.
- `POST /users/password-reset/confirm`: Update password with token.

## License
MIT
