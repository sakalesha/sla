use mongodb::{Database, bson::doc};
use crate::models::{Ticket, SlaPolicy, TicketSla, SlaStatus};

pub async fn run_sla_assignment(
    db: &Database,
    ticket: &Ticket,
) -> Result<Option<TicketSla>, mongodb::error::Error> {
    let ticket_id = match ticket.id {
        Some(id) => id,
        None => return Ok(None),
    };

    // 1. Find matching SLA policy for this ticket's priority
    let policies_col = db.collection::<SlaPolicy>("sla_policies");
    
    // We serialize the priority to match it in BSON
    let priority_bson = mongodb::bson::to_bson(&ticket.priority)
        .unwrap_or(mongodb::bson::Bson::Null);

    let policy = policies_col
        .find_one(doc! { "priority": priority_bson })
        .await?;

    let policy = match policy {
        Some(p) => p,
        None => {
            println!("No SLA policy found for priority {:?}", ticket.priority);
            return Ok(None);
        }
    };

    // 2. Calculate target deadlines from ticket creation time
    let response_due = ticket.created_at + chrono::Duration::minutes(policy.response_target_minutes);
    let resolution_due = ticket.created_at + chrono::Duration::minutes(policy.resolution_target_minutes);

    // 3. Upsert the SLA record in the `ticket_slas` collection
    let slas_col = db.collection::<TicketSla>("ticket_slas");
    let existing_sla = slas_col
        .find_one(doc! { "ticket_id": ticket_id })
        .await?;

    let ticket_sla = match existing_sla {
        Some(mut existing) => {
            // Only update deadlines if the SLA is still active
            if existing.status == SlaStatus::Active {
                existing.response_due = response_due;
                existing.resolution_due = resolution_due;
                slas_col
                    .replace_one(doc! { "_id": existing.id.unwrap() }, &existing)
                    .await?;
                println!("Updated SLA deadlines for ticket {}", ticket_id.to_hex());
            }
            existing
        }
        None => {
            let new_sla = TicketSla {
                id: None,
                ticket_id,
                response_due,
                resolution_due,
                status: SlaStatus::Active,
                first_response_at: None,
                resolved_at: None,
            };
            let insert_result = slas_col.insert_one(&new_sla).await?;
            let mut inserted = new_sla;
            inserted.id = insert_result.inserted_id.as_object_id();
            println!("Assigned new SLA to ticket {}", ticket_id.to_hex());
            inserted
        }
    };

    Ok(Some(ticket_sla))
}
