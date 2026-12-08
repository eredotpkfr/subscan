use serde::Serializer;
use time::SignedDuration;

/// Serializer method to convert [`SignedDuration`] objects to [`i64`] seconds
///
/// # Examples
///
/// ```
/// use subscan::utilities::serializers::duration_to_seconds;
/// use time::SignedDuration;
/// use serde_json::Serializer;
///
/// let mut buffer = Vec::new();
/// let mut serializer = Serializer::new(&mut buffer);
///
/// let serialized = duration_to_seconds(&SignedDuration::ZERO, &mut serializer);
///
/// assert_eq!(String::from_utf8(buffer).unwrap(), "0");
/// ```
pub fn duration_to_seconds<S>(td: &SignedDuration, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_i64(td.whole_seconds())
}
