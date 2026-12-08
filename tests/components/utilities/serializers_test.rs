use subscan::utilities::serializers::duration_to_seconds;
use time::SignedDuration;

#[test]
fn duration_to_seconds_zero_test() {
    let mut buffer = Vec::new();
    let mut serializer = serde_json::Serializer::new(&mut buffer);

    duration_to_seconds(&SignedDuration::ZERO, &mut serializer).unwrap();

    assert_eq!(String::from_utf8(buffer).unwrap(), "0");
}

#[test]
fn duration_to_seconds_positive_test() {
    let mut buffer = Vec::new();
    let mut serializer = serde_json::Serializer::new(&mut buffer);

    duration_to_seconds(&SignedDuration::seconds(3661), &mut serializer).unwrap();

    assert_eq!(String::from_utf8(buffer).unwrap(), "3661");
}

#[test]
fn duration_to_seconds_negative_test() {
    let mut buffer = Vec::new();
    let mut serializer = serde_json::Serializer::new(&mut buffer);

    duration_to_seconds(&SignedDuration::seconds(-5), &mut serializer).unwrap();

    assert_eq!(String::from_utf8(buffer).unwrap(), "-5");
}
