//! Bounded canonical JSON framing for IRMind RPC. This is not a session client.
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::io::{self, Read, Write};
use zeroize::Zeroizing;

pub const MAGIC_V2: &[u8] = b"IRMIND-RPC-V2\0";
pub const MAX_FRAME: usize = 64 * 1024;
const MAX_DEPTH: usize = 16;
const MAX_NODES: usize = 4096;

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid IRMind RPC frame")
}

fn validate(value: &mut Value, depth: usize, nodes: &mut usize) -> io::Result<()> {
    *nodes += 1;
    if depth > MAX_DEPTH || *nodes > MAX_NODES {
        return Err(invalid());
    }
    match value {
        Value::Array(values) => {
            for value in values {
                validate(value, depth + 1, nodes)?;
            }
        }
        Value::Object(values) => {
            values.sort_keys();
            for value in values.values_mut() {
                validate(value, depth + 1, nodes)?;
            }
        }
        Value::Number(number) if number.as_u64().is_none() => return Err(invalid()),
        _ => {}
    }
    Ok(())
}

/// Decode one bounded canonical value. Callers must also deserialize into a
/// closed message schema before accepting it as a reply or event.
pub fn read_value(reader: &mut impl Read) -> io::Result<Value> {
    let mut prefix = [0; 4];
    reader.read_exact(&mut prefix)?;
    let len = u32::from_be_bytes(prefix) as usize;
    if !(1..=MAX_FRAME).contains(&len) {
        return Err(invalid());
    }
    let mut bytes = vec![0; len];
    reader.read_exact(&mut bytes)?;
    let mut value: Value = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    validate(&mut value, 1, &mut 0)?;
    // Re-encoding rejects duplicate keys, whitespace, key order, nonminimal
    // escapes and ambiguous numeric spellings, as in IRMind's decoder.
    if serde_json::to_vec(&value).map_err(|_| invalid())? != bytes {
        return Err(invalid());
    }
    Ok(value)
}

/// Encode a non-secret RPC message in canonical framing.
pub fn write_value(writer: &mut impl Write, value: &Value) -> io::Result<()> {
    let mut value = value.clone();
    validate(&mut value, 1, &mut 0)?;
    let bytes = serde_json::to_vec(&value).map_err(|_| invalid())?;
    if bytes.is_empty() || bytes.len() > MAX_FRAME {
        return Err(invalid());
    }
    writer.write_all(&(bytes.len() as u32).to_be_bytes())?;
    writer.write_all(&bytes)?;
    writer.flush()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RpcError {
    pub code: u64,
    pub message: String,
}

/// Decode a response against the closed schema for the outstanding method.
/// The response id must match and exactly one of result and error is non-null.
pub fn read_reply<T: DeserializeOwned>(
    reader: &mut impl Read,
    expected_id: u32,
) -> io::Result<Result<T, RpcError>> {
    let value = read_value(reader)?;
    let object = value.as_object().ok_or_else(invalid)?;
    if object.len() != 3
        || !object.contains_key("id")
        || !object.contains_key("result")
        || !object.contains_key("error")
        || value["id"].as_u64() != Some(u64::from(expected_id))
        || expected_id == 0
    {
        return Err(invalid());
    }
    let result = &value["result"];
    let error = &value["error"];
    match (result.is_null(), error.is_null()) {
        (false, true) => serde_json::from_value(result.clone())
            .map(Ok)
            .map_err(|_| invalid()),
        (true, false) => {
            let fault: RpcError = serde_json::from_value(error.clone()).map_err(|_| invalid())?;
            let expected = match fault.code {
                1 => "Unsupported engine protocol version",
                2 => "Invalid engine request",
                3 => "Case or operation not admitted",
                4 => "The case is busy",
                5 => "Engine session expired",
                6 => "Refresh case status and subscribe again",
                7 => "Operation cancelled",
                8 => "Review this request in IRMind /approvals",
                _ => return Err(invalid()),
            };
            if fault.message != expected {
                return Err(invalid());
            }
            Ok(Err(fault))
        }
        _ => Err(invalid()),
    }
}

/// Decode an event using the closed V2 event and payload schemas. The caller
/// must additionally verify the case, cursor and session state.
pub fn read_event(reader: &mut impl Read) -> io::Result<crate::schema::EventEnvelope> {
    serde_json::from_value(read_value(reader)?).map_err(|_| invalid())
}

#[derive(Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request<'a, T> {
    pub id: u32,
    pub method: &'a str,
    pub params: T,
}

/// Send a V2 passphrase submission without placing the secret into a JSON Value.
/// The caller owns a zeroizing input buffer; the generated frame is zeroized on
/// every return path. Neither type nor function implements secret diagnostics.
pub fn write_passphrase_submission(
    writer: &mut impl Write,
    id: u32,
    case_id: &str,
    presentation: &str,
    digest: &str,
    passphrase: Zeroizing<Vec<u8>>,
) -> io::Result<()> {
    fn uuid(s: &str) -> bool {
        s.len() == 36
            && s.bytes().enumerate().all(|(i, b)| match i {
                8 | 13 | 18 | 23 => b == b'-',
                _ => b.is_ascii_digit() || (b'a'..=b'f').contains(&b),
            })
    }
    if id == 0
        || !uuid(case_id)
        || !uuid(presentation)
        || digest.len() != 64
        || !digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        || passphrase.is_empty()
        || passphrase.len() > 4096
        || std::str::from_utf8(&passphrase).is_err()
    {
        return Err(invalid());
    }
    let mut body = Zeroizing::new(Vec::with_capacity(2 * passphrase.len() + 256));
    write!(
        &mut *body,
        "{{\"id\":{id},\"method\":\"approval_submit\",\"params\":{{\"case_id\":\"{case_id}\",\"method\":\"keystore_passphrase\",\"passphrase_hex\":\""
    )?;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for &byte in passphrase.iter() {
        body.push(HEX[(byte >> 4) as usize]);
        body.push(HEX[(byte & 15) as usize]);
    }
    write!(
        &mut *body,
        "\",\"presentation\":\"{presentation}\",\"view_sha256\":\"{digest}\"}}}}"
    )?;
    if body.len() > MAX_FRAME {
        return Err(invalid());
    }
    writer.write_all(&(body.len() as u32).to_be_bytes())?;
    writer.write_all(&body)?;
    writer.flush()
}
