# Accounts CRUD Service

RESTful CRUD service with Actix Web and Google Cloud Spanner.

## Features

- Full CRUD operations for accounts
- Atomic transactions for updates
- Spanner emulator support for local development
- RFC 7807 error responses
- camelCase JSON API

## Project Structure

```
src/
├── main.rs
├── config.rs
└── api/
    ├── responses.rs
    └── accounts/
        ├── models.rs
        ├── create.rs
        ├── get_account.rs
        ├── get_accounts.rs
        ├── update.rs
        └── delete.rs
```

## Prerequisites

- Rust (latest stable)
- Docker and Docker Compose
- curl (for testing)

## Quick Start

### 1. Start the Infrastructure

```bash
# Start Spanner emulator and create database
docker-compose up -d

# Wait for the database to be initialized (check logs)
docker-compose logs -f spanner-init
```

### 2. Run the Application

```bash
# Build and run the service
cargo run
```

The service will start at `http://127.0.0.1:8080`

## API Endpoints

### Health Check
- `GET /health` - Service health status

### Account Management
- `POST /api/accounts` - Create account
- `GET /api/accounts` - List accounts (pagination & filtering)
- `GET /api/accounts/{id}` - Get account by ID
- `PUT /api/accounts/{id}` - Update account (atomic transaction)
- `DELETE /api/accounts/{id}` - Delete account

### Query Parameters (GET /api/accounts)
- `limit` - Number of results (default: 100)
- `offset` - Skip results for pagination (default: 0)
- `accountType` - Filter by type: `standard`, `premium`, `enterprise`

## Configuration

Environment variables (see `.env` file):

- `SERVER_HOST` - Server bind address (default: 127.0.0.1)
- `SERVER_PORT` - Server port (default: 8080)
- `SPANNER_PROJECT_ID` - Spanner project ID (default: test-project)
- `SPANNER_INSTANCE_ID` - Spanner instance ID (default: test-instance)
- `SPANNER_DATABASE_ID` - Spanner database ID (default: test-database)
- `SPANNER_EMULATOR_HOST` - Emulator host (default: localhost:9010)
- `RUST_LOG` - Logging level (default: info)

## Development

### Testing

```bash
cargo test
```

## Development

Each feature is organized in vertical slices with handlers and repository logic in the same file.

## Troubleshooting

### Spanner Emulator Issues

```bash
# Check if emulator is running
docker-compose ps

# View emulator logs
docker-compose logs spanner-emulator

# Restart services
docker-compose down && docker-compose up -d
```

### Database Connection Issues

1. Ensure `SPANNER_EMULATOR_HOST` is set correctly
2. Verify the emulator is accessible: `curl http://localhost:9020`
3. Check that database initialization completed successfully

### Build Issues

```bash
# Clean and rebuild
cargo clean && cargo build

# Update dependencies
cargo update
```

## Production

- Replace emulator with production Spanner credentials
- Add authentication and rate limiting  
- Configure TLS and monitoring
- Set up proper error handling and logging