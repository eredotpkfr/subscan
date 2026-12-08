use serde_json::Value;
use subscan::types::result::metadata::SubscanResultMetadata;

#[test]
fn default_serializes_timestamps_as_epoch_seconds() {
    let metadata = SubscanResultMetadata::default();
    let json: Value = serde_json::to_value(&metadata).unwrap();

    assert!(json["started_at"].is_i64());
    assert!(json["finished_at"].is_i64());
    assert!(json["elapsed"].is_i64());
    assert_eq!(json["elapsed"].as_i64().unwrap(), 0);
}

#[test]
fn from_target_sets_target_field() {
    let metadata = SubscanResultMetadata::from("foo.com");
    let json: Value = serde_json::to_value(&metadata).unwrap();

    assert_eq!(json["target"], "foo.com");
    assert!(json["started_at"].is_i64());
    assert!(json["finished_at"].is_i64());
}
