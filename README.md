# SLA Ticketing System (Rust & MongoDB)

A foundational Service Level Agreement (SLA) ticketing system backend built with Rust (Axum, Tokio) and MongoDB.

## Features
- **Ticket CRUD**: Management of ticket lifecycles and states.
- **SLA Policy CRUD**: Configuration of targets (response and resolution times) for priority levels.
- **SLA Assignment Engine**: Automatic mapping of policies to tickets and calculation of deadlines on creation/priority changes.
- **Classic Layered Architecture**: Modular design separating configurations, models, controllers, routes, and services.

## Local Development

1. Ensure MongoDB is running (default: `mongodb://localhost:27017`).
2. Run `cargo run`.
