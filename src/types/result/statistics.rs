use std::collections::HashMap;

use serde::Serialize;
use time::{OffsetDateTime, SignedDuration};

use super::status::{SkipReason::SkippedByUser, SubscanModuleStatus};
use crate::utilities::serializers::duration_to_seconds;

/// Subscan result statistics data type
pub type SubscanResultStatistics = HashMap<String, SubscanModuleStatistic>;

/// Stores single [`SubscanModule`](crate::types::core::SubscanModule) statistics
#[derive(Clone, Debug, Serialize)]
pub struct SubscanModuleStatistic {
    pub status: SubscanModuleStatus,
    pub count: usize,
    #[serde(with = "time::serde::timestamp")]
    pub started_at: OffsetDateTime,
    #[serde(with = "time::serde::timestamp")]
    pub finished_at: OffsetDateTime,
    #[serde(serialize_with = "duration_to_seconds")]
    pub elapsed: SignedDuration,
}

impl Default for SubscanModuleStatistic {
    fn default() -> Self {
        Self {
            status: SubscanModuleStatus::Started,
            count: 0,
            started_at: OffsetDateTime::now_utc(),
            finished_at: OffsetDateTime::now_utc(),
            elapsed: SignedDuration::ZERO,
        }
    }
}

impl SubscanModuleStatistic {
    /// Create skipped module statistics
    ///
    /// # Examples
    ///
    /// ```
    /// use subscan::types::result::{
    ///     statistics::SubscanModuleStatistic,
    ///     status::SkipReason::SkippedByUser,
    /// };
    ///
    /// let skipped = SubscanModuleStatistic::skipped();
    ///
    /// assert_eq!(skipped.status, SkippedByUser.into());
    /// assert_eq!(skipped.count, 0);
    /// assert_eq!(skipped.elapsed.whole_seconds(), 0);
    /// ```
    pub fn skipped() -> Self {
        Self {
            status: SkippedByUser.into(),
            count: 0,
            started_at: OffsetDateTime::now_utc(),
            finished_at: OffsetDateTime::now_utc(),
            elapsed: SignedDuration::ZERO,
        }
    }

    pub async fn finish_with_status(&mut self, status: SubscanModuleStatus) {
        self.finished_at = OffsetDateTime::now_utc();
        self.status = status;
        self.elapsed = self.finished_at - self.started_at;
    }
}
