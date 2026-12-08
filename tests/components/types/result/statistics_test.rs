use serde_json::Value;
use subscan::types::result::{
    statistics::SubscanModuleStatistic,
    status::{SkipReason::SkippedByUser, SubscanModuleStatus::Finished},
};

#[test]
fn skipped_has_zero_elapsed() {
    let stat = SubscanModuleStatistic::skipped();

    assert_eq!(stat.status, SkippedByUser.into());
    assert_eq!(stat.count, 0);
    assert_eq!(stat.elapsed.whole_seconds(), 0);
}

#[test]
fn default_serializes_as_expected_json() {
    let stat = SubscanModuleStatistic::default();
    let json: Value = serde_json::to_value(&stat).unwrap();

    assert!(json["started_at"].is_i64());
    assert!(json["finished_at"].is_i64());
    assert!(json["elapsed"].is_i64());
    assert_eq!(json["count"].as_i64().unwrap(), 0);
}

#[tokio::test]
async fn finish_with_status_calculates_elapsed() {
    let mut stat = SubscanModuleStatistic::default();

    stat.finish_with_status(Finished).await;

    assert_eq!(stat.status, Finished);
    assert!(stat.elapsed.whole_seconds() >= 0);
    assert!(stat.finished_at >= stat.started_at);
}
