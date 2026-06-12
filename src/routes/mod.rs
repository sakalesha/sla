use axum::{
    routing::{get, post, put},
    Router,
};
use crate::controllers::{AppState, ticket, policy};

pub fn configure_routes(state: AppState) -> Router {
    Router::new()
        // Tickets CRUD + Actions
        .route("/tickets", post(ticket::create_ticket).get(ticket::list_tickets))
        .route("/tickets/:id", get(ticket::get_ticket).put(ticket::update_ticket))
        .route("/tickets/:id/close", post(ticket::close_ticket))
        .route("/tickets/:id/sla", get(ticket::get_ticket_sla))
        
        // SLA Policies CRUD
        .route("/sla-policies", post(policy::create_sla_policy).get(policy::list_sla_policies))
        .route("/sla-policies/:id", put(policy::update_sla_policy).delete(policy::delete_sla_policy))
        
        .with_state(state)
}
