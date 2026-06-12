use mongodb::bson::oid::ObjectId;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SlaStatus {
    Active,
    Met,
    Breached,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TicketSla {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub ticket_id: ObjectId,
    #[serde(with = "mongodb::bson::serde_helpers::chrono_datetime_as_bson_datetime")]
    pub response_due: DateTime<Utc>,
    #[serde(with = "mongodb::bson::serde_helpers::chrono_datetime_as_bson_datetime")]
    pub resolution_due: DateTime<Utc>,
    pub status: SlaStatus,
    #[serde(
        default,
        with = "super::chrono_option_datetime_as_bson_datetime",
        skip_serializing_if = "Option::is_none"
    )]
    pub first_response_at: Option<DateTime<Utc>>,
    #[serde(
        default,
        with = "super::chrono_option_datetime_as_bson_datetime",
        skip_serializing_if = "Option::is_none"
    )]
    pub resolved_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct TicketSlaResponse {
    pub id: String,
    pub ticket_id: String,
    pub response_due: DateTime<Utc>,
    pub resolution_due: DateTime<Utc>,
    pub status: SlaStatus,
    pub first_response_at: Option<DateTime<Utc>>,
    pub resolved_at: Option<DateTime<Utc>>,
}

impl From<TicketSla> for TicketSlaResponse {
    fn from(ts: TicketSla) -> Self {
        Self {
            id: ts.id.map(|oid| oid.to_hex()).unwrap_or_default(),
            ticket_id: ts.ticket_id.to_hex(),
            response_due: ts.response_due,
            resolution_due: ts.resolution_due,
            status: ts.status,
            first_response_at: ts.first_response_at,
            resolved_at: ts.resolved_at,
        }
    }
}
