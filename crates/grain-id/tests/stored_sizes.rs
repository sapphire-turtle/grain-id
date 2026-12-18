//! Stored size is a static fact (7 / 36 / 16 bytes), not a hot path —
//! asserted here so a format change that alters the widths fails the suite.

use grain_id::GrainId;

#[test]
fn stored_sizes() {
    let grain = GrainId::from_u64(0x7abcd1234).unwrap().to_string();
    let uuid = uuid::Uuid::new_v4().to_string();
    let hex = format!("{:016x}", 0x7abcd1234u64);
    assert_eq!(grain.len(), 7);
    assert_eq!(uuid.len(), 36);
    assert_eq!(hex.len(), 16);
}
