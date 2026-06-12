# SLA System Architecture & Database Design

This document details the operational workflow, database schema structures, and entity relationships for the SLA Ticketing System.

---

## 1. Lifecycle & Assignment Workflow

The following flowchart outlines how the SLA Assignment Engine maps SLA Policies to Tickets and tracks deadlines throughout a ticket's life.

```mermaid
graph TD
    A[Ticket Created] --> B{SLA Policy found for Priority?}
    B -- Yes --> C[Compute response_due & resolution_due]
    C --> D[Create TicketSla Document <br> status: ACTIVE]
    B -- No --> E[Log Warning / Skip Assignment]
    
    D --> F[Ticket Status Updated]
    F --> G{Is it First Agent Response?}
    G -- Yes --> H[Set first_response_at <br> Evaluate Response SLA status]
    G -- No --> I{Is Ticket Status RESOLVED / CLOSED?}
    I -- Yes --> J[Set resolved_at <br> Evaluate Resolution SLA status]
    
    H & J --> K{Did actual time exceed due time?}
    K -- Yes --> L[Update status to BREACHED]
    K -- No --> M[Update status to MET]
```

---

## 2. Entity Relationship (ER) Diagram

Although MongoDB is a document-oriented database, the entities maintain logical relationships to track tickets, policy templates, and execution state.

```mermaid
erDiagram
    TICKET {
        ObjectId _id PK
        string title
        string description
        string status "OPEN | ASSIGNED | IN_PROGRESS | RESOLVED | CLOSED"
        string priority "P1 | P2 | P3 | P4"
        string assignee "nullable"
        datetime created_at
        datetime updated_at
    }
    
    SLA_POLICY {
        ObjectId _id PK
        string name
        string priority "P1 | P2 | P3 | P4 (Unique)"
        int64 response_target_minutes
        int64 resolution_target_minutes
    }
    
    TICKET_SLA {
        ObjectId _id PK
        ObjectId ticket_id FK "References TICKET._id"
        datetime response_due
        datetime resolution_due
        string status "ACTIVE | MET | BREACHED"
        datetime first_response_at "nullable"
        datetime resolved_at "nullable"
    }

    TICKET ||--|| TICKET_SLA : "monitored by"
    SLA_POLICY ||--o{ TICKET : "defines targets for"
```

---

## 3. Database Schema Specification

### `sla_policies` Collection
Stores admin-defined SLA templates for different priorities.

| Field | Type | Description |
| :--- | :--- | :--- |
| `_id` | `ObjectId` | Primary Key. |
| `name` | `string` | Human-readable name (e.g., "Critical SLA Policy"). |
| `priority` | `string` | Target Priority level: `P1`, `P2`, `P3`, or `P4`. Unique index. |
| `response_target_minutes` | `int64` | Allotted time to first response in minutes. |
| `resolution_target_minutes` | `int64` | Allotted time to resolution in minutes. |

### `tickets` Collection
Maintains the core ticketing data.

| Field | Type | Description |
| :--- | :--- | :--- |
| `_id` | `ObjectId` | Primary Key. |
| `title` | `string` | Summary of the issue. |
| `description` | `string` | Detailed notes. |
| `status` | `string` | Current status (e.g., `OPEN`, `ASSIGNED`, `IN_PROGRESS`, `RESOLVED`, `CLOSED`). |
| `priority` | `string` | Priority level: `P1`, `P2`, `P3`, or `P4`. Used for SLA policy lookup. |
| `assignee` | `string (optional)` | Username or ID of the assigned agent. |
| `created_at` | `DateTime` | Generation timestamp. |
| `updated_at` | `DateTime` | Last modification timestamp. |

### `ticket_slas` Collection
Tracks individual SLA targets, deadlines, and completion statuses.

| Field | Type | Description |
| :--- | :--- | :--- |
| `_id` | `ObjectId` | Primary Key. |
| `ticket_id` | `ObjectId` | Foreign Key referencing `tickets._id`. Unique index. |
| `response_due` | `DateTime` | Calculated deadline for first reply (`created_at + response_target_minutes`). |
| `resolution_due` | `DateTime` | Calculated deadline for closure (`created_at + resolution_target_minutes`). |
| `status` | `string` | Compliance state: `ACTIVE`, `MET`, or `BREACHED`. |
| `first_response_at` | `DateTime (optional)` | Actual timestamp of the first agent response. |
| `resolved_at` | `DateTime (optional)` | Actual timestamp when the ticket was resolved/closed. |
