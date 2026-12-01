use irmind_gui::wire::{
    MAX_FRAME, read_reply, read_value, write_passphrase_submission, write_value,
};
use serde::Deserialize;
use serde_json::{Value, json};
use zeroize::Zeroizing;

fn framed(payload: &str) -> Vec<u8> {
    let mut frame = (payload.len() as u32).to_be_bytes().to_vec();
    frame.extend_from_slice(payload.as_bytes());
    frame
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HelloReply {
    version: u64,
    session: String,
}

#[test]
fn replies_require_complete_closed_schemas_and_matching_id() {
    let ok = r#"{"error":null,"id":1,"result":{"session":"synthetic","version":2}}"#;
    let result: HelloReply = read_reply(&mut framed(ok).as_slice(), 1).unwrap().unwrap();
    assert_eq!(result.version, 2);
    assert_eq!(result.session, "synthetic");
    for bad in [
        r#"{"error":null,"id":2,"result":{"session":"synthetic","version":2}}"#,
        r#"{"error":null,"id":1,"result":{"extra":0,"session":"synthetic","version":2}}"#,
        r#"{"error":null,"id":1,"result":null}"#,
        r#"{"id":1,"result":{"session":"synthetic","version":2}}"#,
        r#"{"error":{"code":1,"extra":0,"message":"invalid"},"id":1,"result":null}"#,
        r#"{"error":null,"extra":0,"id":1,"result":{"session":"synthetic","version":2}}"#,
    ] {
        assert!(read_reply::<HelloReply>(&mut framed(bad).as_slice(), 1).is_err());
    }
}

#[test]
fn accepts_irmind_canonical_hello_vector() {
    let payload = r#"{"id":1,"method":"hello","params":{"client":"synthetic-gui","version":1}}"#;
    let value = read_value(&mut framed(payload).as_slice()).unwrap();
    let mut encoded = Vec::new();
    write_value(&mut encoded, &value).unwrap();
    assert_eq!(encoded, framed(payload));
}

#[test]
fn rejects_irmind_hostile_vectors_and_limits() {
    let payloads = [
        r#"{"id":1,"id":2,"method":"hello","params":{}}"#,
        r#"{"id":1, "method":"hello","params":{}}"#,
        r#"{"params":{},"method":"hello","id":1}"#,
        r#"{"id":1,"method":"hello","params":{"version":-1}}"#,
        r#"{"id":1,"method":"hello","params":{"version":1.0}}"#,
        r#"{"x":18446744073709551616}"#,
        r#"{"x":"\u0061"}"#,
    ];
    for payload in payloads {
        assert!(
            read_value(&mut framed(payload).as_slice()).is_err(),
            "{payload}"
        );
    }
    for frame in [
        0u32.to_be_bytes().to_vec(),
        ((MAX_FRAME + 1) as u32).to_be_bytes().to_vec(),
        vec![0, 0, 0, 8, b'{'],
    ] {
        assert!(read_value(&mut frame.as_slice()).is_err());
    }
    let deep = (0..16).fold(Value::Null, |v, _| Value::Array(vec![v]));
    let many = Value::Array(vec![Value::Null; 4096]);
    for value in [deep, many] {
        let body = serde_json::to_string(&value).unwrap();
        assert!(read_value(&mut framed(&body).as_slice()).is_err());
    }
}

#[test]
fn secret_frame_matches_engine_v2_format() {
    let id = "10000000-0000-4000-8000-000000000001";
    let digest = "a".repeat(64);
    let mut wire = Zeroizing::new(Vec::new());
    write_passphrase_submission(
        &mut *wire,
        3,
        id,
        id,
        &digest,
        Zeroizing::new("synthetic café".as_bytes().to_vec()),
    )
    .unwrap();
    let value = read_value(&mut wire.as_slice()).unwrap();
    assert_eq!(
        value,
        json!({"id":3,"method":"approval_submit","params":{
            "case_id":id,"presentation":id,"view_sha256":digest,
            "method":"keystore_passphrase","passphrase_hex":"73796e74686574696320636166c3a9"
        }})
    );
}
