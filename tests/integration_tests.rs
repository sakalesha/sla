use sla::config::db::init_db;
use sla::models::{Ticket, TicketStatus, Priority, SlaPolicy, TicketSla, SlaStatus};
use sla::services::sla_engine::run_sla_assignment;
use mongodb::bson::{doc, oid::ObjectId};
use chrono::{Utc, Duration};
use std::env;

#[tokio::test]
async fn test_sla_assignment_engine() {
    // 1. Initialize MongoDB connection for test
    env::set_var("MONGODB_DATABASE", "sla_system_test");
    let db = init_db().await.expect("Failed to connect to MongoDB");

    // Clear test collections to ensure a clean state
    let tickets_col = db.collection::<Ticket>("tickets");
    let policies_col = db.collection::<SlaPolicy>("sla_policies");
    let slas_col = db.collection::<TicketSla>("ticket_slas");
    
    tickets_col.delete_many(doc! {}).await.unwrap();
    policies_col.delete_many(doc! {}).await.unwrap();
    slas_col.delete_many(doc! {}).await.unwrap();

    // 2. Seed an SLA policy for Critical (P1) priority
    let p1_policy = SlaPolicy {
        id: None,
        name: "Critical P1 Policy".to_string(),
        priority: Priority::P1,
        response_target_minutes: 15,    // 15 min response target
        resolution_target_minutes: 240, // 4 hours resolution target
    };
    let policy_insert = policies_col.insert_one(&p1_policy).await.unwrap();
    let mut seeded_policy = p1_policy;
    seeded_policy.id = policy_insert.inserted_id.as_object_id();

    // 3. Create a P1 ticket
    let now = Utc::now();
    let ticket = Ticket {
        id: None,
        title: "Database Outage".to_string(),
        description: "Production db is not responding".to_string(),
        status: TicketStatus::Open,
        priority: Priority::P1,
        assignee: None,
        created_at: now,
        updated_at: now,
    };
    let ticket_insert = tickets_col.insert_one(&ticket).await.unwrap();
    let mut created_ticket = ticket;
    created_ticket.id = ticket_insert.inserted_id.as_object_id();

    // 4. Run SLA assignment engine
    let assigned_sla_opt = run_sla_assignment(&db, &created_ticket)
        .await
        .expect("SLA assignment failed");

    // 5. Verify SLA record is created and matches targets
    assert!(assigned_sla_opt.is_some(), "SLA should be assigned");
    let assigned_sla = assigned_sla_opt.unwrap();
    assert_eq!(assigned_sla.ticket_id, created_ticket.id.unwrap());
    assert_eq!(assigned_sla.status, SlaStatus::Active);

    // Verify calculated deadlines are correct
    let expected_resp = created_ticket.created_at + Duration::minutes(15);
    let expected_res = created_ticket.created_at + Duration::minutes(240);
    
    // Check difference is less than a second due to sub-second precision differences if any
    assert!((assigned_sla.response_due - expected_resp).num_seconds().abs() <= 1);
    assert!((assigned_sla.resolution_due - expected_res).num_seconds().abs() <= 1);

    // 6. Clean up test database collections
    tickets_col.delete_many(doc! {}).await.unwrap();
    policies_col.delete_many(doc! {}).await.unwrap();
    slas_col.delete_many(doc! {}).await.unwrap();
}
