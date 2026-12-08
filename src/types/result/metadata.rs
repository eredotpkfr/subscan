use serde::Serialize;
use time::{OffsetDateTime, SignedDuration};

use crate::utilities::serializers::duration_to_seconds;

/// [`SubscanResult`](crate::types::result::subscan::SubscanResult) metadata struct definition
#[derive(Clone, Debug, Serialize)]
pub struct SubscanResultMetadata {
    pub target: String,
    #[serde(with = "time::serde::timestamp")]
    pub started_at: OffsetDateTime,
    #[serde(with = "time::serde::timestamp")]
    pub finished_at: OffsetDateTime,
    #[serde(serialize_with = "duration_to_seconds")]
    pub elapsed: SignedDuration,
}

impl Default for SubscanResultMetadata {
    fn default() -> Self {
        Self {
            target: String::new(),
            started_at: OffsetDateTime::now_utc(),
            finished_at: OffsetDateTime::now_utc(),
            elapsed: SignedDuration::ZERO,
        }
    }
}

impl From<&str> for SubscanResultMetadata {
    fn from(target: &str) -> Self {
        Self {
            target: target.to_string(),
            started_at: OffsetDateTime::now_utc(),
            finished_at: OffsetDateTime::now_utc(),
            elapsed: SignedDuration::ZERO,
        }
    }
}
