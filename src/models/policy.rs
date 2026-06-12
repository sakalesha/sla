use mongodb::bson::oid::ObjectId;
use serde::{Serialize, Deserialize};
use super::Priority;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SlaPolicy {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub name: String,
    pub priority: Priority,
    pub response_target_minutes: i64,
    pub resolution_target_minutes: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateSlaPolicyRequest {
    pub name: String,
    pub priority: Priority,
    pub response_target_minutes: i64,
    pub resolution_target_minutes: i64,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSlaPolicyRequest {
    pub name: Option<String>,
    pub response_target_minutes: Option<i64>,
    pub resolution_target_minutes: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct SlaPolicyResponse {
    pub id: String,
    pub name: String,
    pub priority: Priority,
    pub response_target_minutes: i64,
    pub resolution_target_minutes: i64,
}

impl From<SlaPolicy> for SlaPolicyResponse {
    fn from(p: SlaPolicy) -> Self {
        Self {
            id: p.id.map(|oid| oid.to_hex()).unwrap_or_default(),
            name: p.name,
            priority: p.priority,
            response_target_minutes: p.response_target_minutes,
            resolution_target_minutes: p.resolution_target_minutes,
        }
    }
}
