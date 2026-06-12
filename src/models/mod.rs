use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Priority {
    P1,
    P2,
    P3,
    P4,
}

pub mod chrono_option_datetime_as_bson_datetime {
    use serde::{Deserialize, Deserializer, Serializer};
    use chrono::{DateTime, Utc};

    pub fn serialize<S>(
        date: &Option<DateTime<Utc>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match date {
            Some(dt) => mongodb::bson::serde_helpers::chrono_datetime_as_bson_datetime::serialize(dt, serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(
        deserializer: D,
    ) -> Result<Option<DateTime<Utc>>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let opt = Option::<mongodb::bson::DateTime>::deserialize(deserializer)?;
        Ok(opt.map(|bdt| bdt.to_chrono()))
    }
}

pub mod ticket;
pub mod policy;
pub mod sla;

pub use ticket::{Ticket, TicketStatus, TicketResponse, CreateTicketRequest, UpdateTicketRequest};
pub use policy::{SlaPolicy, SlaPolicyResponse, CreateSlaPolicyRequest, UpdateSlaPolicyRequest};
pub use sla::{TicketSla, SlaStatus, TicketSlaResponse};
