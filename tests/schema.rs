use irmind_gui::schema::{CaseStatusResult, EventEnvelope};
use irmind_gui::wire::read_value;

fn decode(s: &str) -> serde_json::Value {
    let mut framed = (s.len() as u32).to_be_bytes().to_vec();
    framed.extend_from_slice(s.as_bytes());
    read_value(&mut framed.as_slice()).unwrap()
}

#[test]
fn events_accept_only_known_kinds_states_and_fields() {
    let good = r#"{"case_id":"synthetic","kind":"turn_state","payload":{"clipped":false,"state":"answer","text":"<script>hostile</script>"},"seq":1}"#;
    assert!(serde_json::from_value::<EventEnvelope>(decode(good)).is_ok());
    for bad in [
        r#"{"case_id":"synthetic","kind":"turn_state","payload":{"extra":1,"state":"started"},"seq":1}"#,
        r#"{"case_id":"synthetic","extra":1,"kind":"turn_state","payload":{"state":"started"},"seq":1}"#,
        r#"{"case_id":"synthetic","kind":"turn_state","payload":{"state":"unknown"},"seq":1}"#,
        r#"{"case_id":"synthetic","kind":"unknown","payload":{"state":"started"},"seq":1}"#,
    ] {
        assert!(
            serde_json::from_value::<EventEnvelope>(decode(bad)).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn status_requires_nullable_fields_and_rejects_unknown_fields() {
    let status = r#"{"case_id":"synthetic","cursor":1,"evidence":{"decoder_rejections":0,"folder_failed":0,"folder_skipped":0,"indexed_summary":null,"integrity_matches":0,"integrity_mismatches":0,"local_evidence_blobs":0,"sources":0},"sealed":false}"#;
    assert!(serde_json::from_value::<CaseStatusResult>(decode(status)).is_ok());
    let absent = status.replace("\"indexed_summary\":null,", "");
    assert!(serde_json::from_value::<CaseStatusResult>(decode(&absent)).is_err());
}
