use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use mongodb::bson::{doc, oid::ObjectId};

use crate::models::{
    SlaPolicy, SlaPolicyResponse, CreateSlaPolicyRequest, UpdateSlaPolicyRequest,
};
use crate::controllers::{AppState, AppError};

pub async fn create_sla_policy(
    State(state): State<AppState>,
    Json(payload): Json<CreateSlaPolicyRequest>,
) -> Result<Json<SlaPolicyResponse>, AppError> {
    let policies_col = state.db.collection::<SlaPolicy>("sla_policies");
    
    // Prevent duplicate policy for the same priority level
    let priority_bson = mongodb::bson::to_bson(&payload.priority).unwrap();
    let existing = policies_col.find_one(doc! { "priority": priority_bson.clone() }).await?;
    if existing.is_some() {
        return Err(AppError::BadRequest(format!(
            "SLA Policy for priority {:?} already exists. Update it instead.",
            payload.priority
        )));
    }

    let new_policy = SlaPolicy {
        id: None,
        name: payload.name,
        priority: payload.priority,
        response_target_minutes: payload.response_target_minutes,
        resolution_target_minutes: payload.resolution_target_minutes,
    };

    let insert_result = policies_col.insert_one(&new_policy).await?;
    let mut inserted = new_policy;
    inserted.id = insert_result.inserted_id.as_object_id();

    Ok(Json(SlaPolicyResponse::from(inserted)))
}

pub async fn list_sla_policies(
    State(state): State<AppState>,
) -> Result<Json<Vec<SlaPolicyResponse>>, AppError> {
    let policies_col = state.db.collection::<SlaPolicy>("sla_policies");
    let mut cursor = policies_col.find(doc! {}).await?;
    let mut policies = Vec::new();
    while cursor.advance().await? {
        policies.push(SlaPolicyResponse::from(cursor.deserialize_current()?));
    }
    Ok(Json(policies))
}

pub async fn update_sla_policy(
    State(state): State<AppState>,
    Path(id_str): Path<String>,
    Json(payload): Json<UpdateSlaPolicyRequest>,
) -> Result<Json<SlaPolicyResponse>, AppError> {
    let oid = ObjectId::parse_str(&id_str)
        .map_err(|_| AppError::BadRequest("Invalid SLA Policy ID format".to_string()))?;
    
    let policies_col = state.db.collection::<SlaPolicy>("sla_policies");
    let existing = policies_col.find_one(doc! { "_id": oid }).await?;
    
    let mut policy = match existing {
        Some(p) => p,
        None => return Err(AppError::NotFound("SLA Policy not found".to_string())),
    };

    if let Some(name) = payload.name {
        policy.name = name;
    }
    if let Some(resp) = payload.response_target_minutes {
        policy.response_target_minutes = resp;
    }
    if let Some(res) = payload.resolution_target_minutes {
        policy.resolution_target_minutes = res;
    }

    policies_col.replace_one(doc! { "_id": oid }, &policy).await?;

    Ok(Json(SlaPolicyResponse::from(policy)))
}

pub async fn delete_sla_policy(
    State(state): State<AppState>,
    Path(id_str): Path<String>,
) -> Result<StatusCode, AppError> {
    let oid = ObjectId::parse_str(&id_str)
        .map_err(|_| AppError::BadRequest("Invalid SLA Policy ID format".to_string()))?;
    
    let policies_col = state.db.collection::<SlaPolicy>("sla_policies");
    let result = policies_col.delete_one(doc! { "_id": oid }).await?;
    
    if result.deleted_count == 0 {
        Err(AppError::NotFound("SLA Policy not found".to_string()))
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}
