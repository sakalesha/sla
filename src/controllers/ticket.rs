use axum::{
    extract::{Path, State},
    Json,
};
use mongodb::bson::{doc, oid::ObjectId};
use chrono::Utc;

use crate::models::{
    Ticket, TicketStatus, TicketResponse, CreateTicketRequest, UpdateTicketRequest,
    TicketSla, TicketSlaResponse,
};
use crate::controllers::{AppState, AppError};
use crate::services::sla_engine;

pub async fn create_ticket(
    State(state): State<AppState>,
    Json(payload): Json<CreateTicketRequest>,
) -> Result<Json<TicketResponse>, AppError> {
    let tickets_col = state.db.collection::<Ticket>("tickets");
    let now = Utc::now();
    let new_ticket = Ticket {
        id: None,
        title: payload.title,
        description: payload.description,
        status: TicketStatus::Open,
        priority: payload.priority,
        assignee: payload.assignee,
        created_at: now,
        updated_at: now,
    };

    let insert_result = tickets_col.insert_one(&new_ticket).await?;
    let mut inserted_ticket = new_ticket;
    inserted_ticket.id = insert_result.inserted_id.as_object_id();

    // Trigger SLA Assignment Engine
    if let Err(e) = sla_engine::run_sla_assignment(&state.db, &inserted_ticket).await {
        println!("SLA assignment failed for ticket {}: {}", inserted_ticket.id.unwrap().to_hex(), e);
    }

    Ok(Json(TicketResponse::from(inserted_ticket)))
}

pub async fn get_ticket(
    State(state): State<AppState>,
    Path(id_str): Path<String>,
) -> Result<Json<TicketResponse>, AppError> {
    let oid = ObjectId::parse_str(&id_str)
        .map_err(|_| AppError::BadRequest("Invalid Ticket ID format".to_string()))?;
    
    let tickets_col = state.db.collection::<Ticket>("tickets");
    let ticket = tickets_col.find_one(doc! { "_id": oid }).await?;
    
    match ticket {
        Some(t) => Ok(Json(TicketResponse::from(t))),
        None => Err(AppError::NotFound("Ticket not found".to_string())),
    }
}

pub async fn update_ticket(
    State(state): State<AppState>,
    Path(id_str): Path<String>,
    Json(payload): Json<UpdateTicketRequest>,
) -> Result<Json<TicketResponse>, AppError> {
    let oid = ObjectId::parse_str(&id_str)
        .map_err(|_| AppError::BadRequest("Invalid Ticket ID format".to_string()))?;
    
    let tickets_col = state.db.collection::<Ticket>("tickets");
    let existing_ticket = tickets_col.find_one(doc! { "_id": oid }).await?;
    
    let mut ticket = match existing_ticket {
        Some(t) => t,
        None => return Err(AppError::NotFound("Ticket not found".to_string())),
    };

    let mut priority_changed = false;

    if let Some(title) = payload.title {
        ticket.title = title;
    }
    if let Some(description) = payload.description {
        ticket.description = description;
    }
    if let Some(status) = payload.status {
        ticket.status = status;
    }
    if let Some(priority) = payload.priority {
        if ticket.priority != priority {
            ticket.priority = priority;
            priority_changed = true;
        }
    }
    if let Some(assignee) = payload.assignee {
        ticket.assignee = assignee;
    }

    ticket.updated_at = Utc::now();

    tickets_col.replace_one(doc! { "_id": oid }, &ticket).await?;

    // If priority changed, re-run SLA Assignment Engine
    if priority_changed {
        if let Err(e) = sla_engine::run_sla_assignment(&state.db, &ticket).await {
            println!("SLA re-assignment failed: {}", e);
        }
    }

    Ok(Json(TicketResponse::from(ticket)))
}

pub async fn list_tickets(
    State(state): State<AppState>,
) -> Result<Json<Vec<TicketResponse>>, AppError> {
    let tickets_col = state.db.collection::<Ticket>("tickets");
    let mut cursor = tickets_col.find(doc! {}).await?;
    let mut tickets = Vec::new();
    while cursor.advance().await? {
        tickets.push(TicketResponse::from(cursor.deserialize_current()?));
    }
    Ok(Json(tickets))
}

pub async fn close_ticket(
    State(state): State<AppState>,
    Path(id_str): Path<String>,
) -> Result<Json<TicketResponse>, AppError> {
    let oid = ObjectId::parse_str(&id_str)
        .map_err(|_| AppError::BadRequest("Invalid Ticket ID format".to_string()))?;
    
    let tickets_col = state.db.collection::<Ticket>("tickets");
    let existing_ticket = tickets_col.find_one(doc! { "_id": oid }).await?;
    
    let mut ticket = match existing_ticket {
        Some(t) => t,
        None => return Err(AppError::NotFound("Ticket not found".to_string())),
    };

    ticket.status = TicketStatus::Closed;
    ticket.updated_at = Utc::now();

    tickets_col.replace_one(doc! { "_id": oid }, &ticket).await?;

    Ok(Json(TicketResponse::from(ticket)))
}

pub async fn get_ticket_sla(
    State(state): State<AppState>,
    Path(id_str): Path<String>,
) -> Result<Json<TicketSlaResponse>, AppError> {
    let oid = ObjectId::parse_str(&id_str)
        .map_err(|_| AppError::BadRequest("Invalid Ticket ID format".to_string()))?;
    
    let slas_col = state.db.collection::<TicketSla>("ticket_slas");
    let sla = slas_col.find_one(doc! { "ticket_id": oid }).await?;
    
    match sla {
        Some(s) => Ok(Json(TicketSlaResponse::from(s))),
        None => Err(AppError::NotFound("SLA record not found for this ticket".to_string())),
    }
}
