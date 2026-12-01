//! Closed schemas for IRMind RPC V2. Session and state validation are separate.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Hello<'a> {
    pub client: &'a str,
    pub version: u64,
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Case<'a> {
    pub case_id: &'a str,
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Subscribe<'a> {
    pub case_id: &'a str,
    pub after: u64,
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StartTurn<'a> {
    pub case_id: &'a str,
    pub text: &'a str,
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Cancel<'a> {
    pub case_id: &'a str,
    pub operation: &'a str,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Approve,
    Deny,
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalPrepare<'a> {
    pub case_id: &'a str,
    pub request_id: Option<&'a str>,
    pub decision: Decision,
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalIdentify<'a> {
    pub case_id: &'a str,
    pub presentation: &'a str,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelloResult {
    pub session: String,
    pub version: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenCaseResult {
    pub case_id: String,
    pub anchor: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseStatusResult {
    pub case_id: String,
    pub cursor: u64,
    pub sealed: bool,
    pub evidence: Evidence,
}

fn required_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(deserializer)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub sources: u64,
    pub local_evidence_blobs: u64,
    pub decoder_rejections: u64,
    pub folder_skipped: u64,
    pub folder_failed: u64,
    pub integrity_matches: u64,
    pub integrity_mismatches: u64,
    #[serde(deserialize_with = "required_option")]
    pub indexed_summary: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubscribeResult {
    pub cursor: u64,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartTurnResult {
    pub operation: String,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CancelResult {
    pub accepted: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalView {
    pub action: String,
    pub args: BTreeMap<String, String>,
    pub case_id: String,
    pub decision: Decision,
    pub effective_scope: String,
    pub expires_at: u64,
    pub request_id: String,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthenticationMethod {
    KeystorePassphrase,
    TouchId,
    WindowsHello,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalPrepareResult {
    pub presentation: String,
    pub view: ApprovalView,
    pub view_sha256: String,
    pub code: String,
    pub methods: Vec<AuthenticationMethod>,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubmitState {
    Authenticating,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalSubmitResult {
    pub state: SubmitState,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalState {
    Ready,
    Authenticating,
    Approved,
    Denied,
    ReauthFailed,
    Expired,
    Stale,
    Cancelled,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalStatusResult {
    pub state: ApprovalState,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalCancelResult {
    pub cancelled: bool,
}

#[derive(Debug)]
pub struct EventEnvelope {
    pub case_id: String,
    pub seq: u64,
    pub event: Event,
}

impl<'de> Deserialize<'de> for EventEnvelope {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error as _;
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Raw {
            case_id: String,
            seq: u64,
            kind: String,
            payload: serde_json::Value,
        }
        let raw = Raw::deserialize(deserializer)?;
        let object = raw
            .payload
            .as_object()
            .ok_or_else(|| D::Error::custom("invalid event payload"))?;
        let state = object
            .get("state")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| D::Error::custom("missing event state"))?;
        let valid_keys = if raw.kind == "turn_state" && state == "answer" {
            object.len() == 3 && object.contains_key("text") && object.contains_key("clipped")
        } else {
            object.len() == 1
        };
        if !valid_keys {
            return Err(D::Error::custom("unknown event payload field"));
        }
        let event =
            serde_json::from_value(serde_json::json!({"kind":raw.kind,"payload":raw.payload}))
                .map_err(D::Error::custom)?;
        Ok(Self {
            case_id: raw.case_id,
            seq: raw.seq,
            event,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", content = "payload", rename_all = "snake_case")]
pub enum Event {
    CaseStatus(CaseEvent),
    TurnState(TurnEvent),
    ToolProjection(ToolEvent),
    ApprovalState(ApprovalEvent),
}
#[derive(Debug, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum CaseEvent {
    Created,
    Sealed,
    EvidenceAdded,
    ResyncRequired,
}
#[derive(Debug, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum TurnEvent {
    Started,
    ModelRequested,
    Cancelled,
    ModelError,
    SubagentCheckpoint,
    Answer { text: String, clipped: bool },
}
#[derive(Debug, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum ToolEvent {
    Proposed,
    Settled,
}
#[derive(Debug, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum ApprovalEvent {
    ReviewInTui,
    GrantedInIrmind,
    DeniedInIrmind,
}
