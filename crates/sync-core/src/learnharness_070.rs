//! LearnHarness 0.7.0 durable text conversations and chat-linked graph records.
//! Validation preserves original bytes and excludes media, imported files,
//! side chats and structured credential fields.
use crate::Payload;
use serde_json::{Map, Value};
use std::collections::BTreeSet;

pub const FORMAT: &str = "learnharness-0.7.0-disposable-v1";
pub fn supported_path(path: &str) -> bool {
    crate::learnharness_061::supported_path(path)
}
pub fn validate(payload: &Payload) -> Result<(), String> {
    crate::learnharness_061::validate_with_policy(payload, true)
}

const PROVIDERS: &[&str] = &[
    "anthropic",
    "openai",
    "openrouter",
    "google",
    "deepseek",
    "mistral",
    "xai",
    "groq",
    "together",
    "cerebras",
    "fireworks",
    "custom",
    "chatgpt",
];
const APIS: &[&str] = &[
    "anthropic-messages",
    "openai-completions",
    "openai-responses",
    "google-generative-ai",
];
fn object<'a>(v: &'a Value, name: &str) -> Result<&'a Map<String, Value>, String> {
    v.as_object().ok_or_else(|| format!("Invalid {name}"))
}
fn field<'a>(o: &'a Map<String, Value>, key: &str) -> Result<&'a Value, String> {
    o.get(key).ok_or_else(|| format!("Missing {key}"))
}
fn string<'a>(o: &'a Map<String, Value>, key: &str) -> Result<&'a str, String> {
    field(o, key)?
        .as_str()
        .ok_or_else(|| format!("Invalid {key}"))
}
fn rows<'a>(o: &'a Map<String, Value>, key: &str) -> Result<&'a [Value], String> {
    field(o, key)?
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("Invalid {key}"))
}
fn known_fields(o: &Map<String, Value>, allowed: &[&str]) -> Result<(), String> {
    if o.keys().all(|k| allowed.contains(&k.as_str())) {
        Ok(())
    } else {
        Err("Unsupported LearnHarness record field".into())
    }
}
fn model(v: &Value) -> Result<String, String> {
    let m = object(v, "model")?;
    known_fields(m, &["provider", "id"])?;
    let provider = string(m, "provider")?;
    let id = string(m, "id")?;
    if !PROVIDERS.contains(&provider) || id.is_empty() || id.len() > 256 || id.contains('\0') {
        return Err("Unsupported model selection".into());
    }
    Ok(format!("{provider}:{id}"))
}
fn no_private_fields(v: &Value, depth: usize) -> Result<(), String> {
    if depth > 32 {
        return Err("Nested conversation data exceeds limit".into());
    }
    match v {
        Value::Object(o) => {
            for (key, value) in o {
                let key = key.to_ascii_lowercase().replace(['_', '-'], "");
                if matches!(
                    key.as_str(),
                    "apikey"
                        | "authtoken"
                        | "accesstoken"
                        | "refreshtoken"
                        | "token"
                        | "password"
                        | "secret"
                        | "clientsecret"
                        | "privatekey"
                        | "cookie"
                        | "setcookie"
                        | "credential"
                        | "credentials"
                        | "authorization"
                        | "base64"
                        | "filecontent"
                        | "path"
                        | "filepath"
                        | "sourcepath"
                        | "localpath"
                        | "absolutepath"
                        | "imagebase64"
                        | "imagedata"
                        | "attachment"
                ) {
                    return Err(
                        "Structured credential or attachment field is not transferable".into(),
                    );
                }
                no_private_fields(value, depth + 1)?;
            }
        }
        Value::Array(a) => {
            for value in a {
                no_private_fields(value, depth + 1)?;
            }
        }
        _ => {}
    }
    Ok(())
}
fn blocks(v: &Value, calls: &mut BTreeSet<String>, allow_calls: bool) -> Result<(), String> {
    for block in v.as_array().ok_or("Unsupported message content")? {
        let b = object(block, "message part")?;
        match string(b, "type")? {
            "text" => {
                known_fields(b, &["type", "text"])?;
                string(b, "text")?;
            }
            "thinking" if allow_calls => {
                known_fields(b, &["type", "thinking", "thinkingSignature"])?;
                string(b, "thinking")?;
                if b.get("thinkingSignature").is_some_and(|v| !v.is_string()) {
                    return Err("Invalid thinking signature".into());
                }
            }
            "toolCall" if allow_calls => {
                known_fields(b, &["type", "id", "name", "arguments"])?;
                let id = string(b, "id")?;
                if id.is_empty() || !calls.insert(id.to_owned()) || string(b, "name")?.is_empty() {
                    return Err("Invalid tool call".into());
                }
                no_private_fields(field(b, "arguments")?, 0)?;
            }
            _ => return Err("Media or unknown message part is unsupported".into()),
        }
    }
    Ok(())
}
pub(crate) fn inspect_chat(
    bytes: &[u8],
    path: &str,
) -> Result<(String, BTreeSet<String>, bool), String> {
    let root: Value = serde_json::from_slice(bytes).map_err(|_| "Malformed 0.7.0 chat")?;
    let chat = object(&root, "chat")?;
    known_fields(
        chat,
        &[
            "version",
            "id",
            "title",
            "createdAt",
            "updatedAt",
            "messages",
            "kind",
            "turns",
            "extractions",
            "settings",
            "tree",
        ],
    )?;
    if chat.get("version").is_some_and(|v| v.as_u64() != Some(2)) {
        return Err("Unsupported chat version".into());
    }
    let id = string(chat, "id")?;
    if path != format!("chats/{id}.json") || !crate::learnharness_061::generated_id(id, "chat_") {
        return Err("Invalid chat identity".into());
    }
    for key in ["title", "createdAt", "updatedAt"] {
        if string(chat, key)?.trim().is_empty() {
            return Err(format!("Empty {key}"));
        }
    }
    if chat
        .get("kind")
        .is_some_and(|v| v.as_str() != Some("practice"))
    {
        return Err("Unsupported chat kind".into());
    }
    if let Some(settings) = chat.get("settings") {
        let settings = object(settings, "chat settings")?;
        known_fields(settings, &["model", "thinkingLevel"])?;
        if let Some(choice) = settings.get("model") {
            model(choice)?;
        }
        if settings
            .get("thinkingLevel")
            .is_some_and(|v| !v.is_string())
        {
            return Err("Invalid thinking level".into());
        }
    }
    if let Some(tree) = chat.get("tree") {
        inspect_tree(tree)?;
    }
    let mut ids = BTreeSet::new();
    let mut calls = BTreeSet::new();
    let mut results = Vec::new();
    for message in rows(chat, "messages")? {
        let m = object(message, "message")?;
        let mid = string(m, "id")?;
        if mid.is_empty()
            || mid.len() > 128
            || !mid
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            || !ids.insert(mid.to_owned())
        {
            return Err("Invalid or duplicate message identity".into());
        }
        if field(m, "timestamp")?.as_u64().is_none() {
            return Err("Invalid message timestamp".into());
        }
        match string(m, "role")? {
            "user" => {
                known_fields(m, &["id", "role", "content", "timestamp"])?;
                string(m, "content")?;
            }
            "assistant" => {
                known_fields(
                    m,
                    &[
                        "id",
                        "role",
                        "content",
                        "api",
                        "provider",
                        "model",
                        "usage",
                        "stopReason",
                        "timestamp",
                        "responseId",
                        "rawStopReason",
                        "durationMs",
                        "thinkingLevel",
                    ],
                )?;
                let provider = string(m, "provider")?;
                let api = string(m, "api")?;
                if !(PROVIDERS.contains(&provider)
                    && APIS.contains(&api)
                    && (provider != "chatgpt" || api == "openai-responses")
                    || provider == "synthetic" && api == "faux")
                {
                    return Err("Unsupported model provider or API".into());
                }
                if string(m, "model")?.is_empty()
                    || !["stop", "length", "toolUse", "error", "aborted", "deferred"]
                        .contains(&string(m, "stopReason")?)
                {
                    return Err("Unsupported model turn".into());
                }
                no_private_fields(field(m, "usage")?, 0)?;
                blocks(field(m, "content")?, &mut calls, true)?;
            }
            "toolResult" => {
                known_fields(
                    m,
                    &[
                        "id",
                        "role",
                        "toolCallId",
                        "toolName",
                        "content",
                        "details",
                        "isError",
                        "timestamp",
                    ],
                )?;
                results.push(string(m, "toolCallId")?.to_owned());
                if string(m, "toolName")?.is_empty() || field(m, "isError")?.as_bool().is_none() {
                    return Err("Invalid tool result".into());
                }
                blocks(field(m, "content")?, &mut BTreeSet::new(), false)?;
                if let Some(details) = m.get("details") {
                    no_private_fields(details, 0)?;
                }
            }
            "custom" => {
                known_fields(
                    m,
                    &[
                        "id",
                        "role",
                        "customType",
                        "content",
                        "display",
                        "details",
                        "timestamp",
                    ],
                )?;
                if string(m, "customType")?.is_empty() {
                    return Err("Invalid custom message".into());
                }
                string(m, "content")?;
                if let Some(details) = m.get("details") {
                    no_private_fields(details, 0)?;
                }
            }
            _ => return Err("Unsupported message role".into()),
        }
    }
    if results.iter().any(|id| !calls.contains(id)) {
        return Err("Orphan tool result".into());
    }
    if let Some(turns) = chat.get("turns") {
        let mut turn_ids = BTreeSet::new();
        for turn in turns.as_array().ok_or("Invalid turns")? {
            let t = object(turn, "turn")?;
            known_fields(t, &["id", "messageId", "at", "model", "steps"])?;
            if !turn_ids.insert(string(t, "id")?)
                || string(t, "messageId")?.is_empty()
                || string(t, "at")?.is_empty()
                || string(t, "model")?.is_empty()
                || !field(t, "steps")?.is_array()
            {
                return Err("Invalid turn association".into());
            }
            no_private_fields(field(t, "steps")?, 0)?;
        }
    }
    let extraction = chat
        .get("extractions")
        .is_some_and(|v| v.as_array().is_some_and(|a| !a.is_empty()));
    if let Some(extractions) = chat.get("extractions") {
        if !extractions.is_array() {
            return Err("Invalid extractions".into());
        }
        no_private_fields(extractions, 0)?;
    }
    Ok((id.to_owned(), ids, extraction))
}
fn inspect_tree(v: &Value) -> Result<(), String> {
    let tree = object(v, "plan tree")?;
    known_fields(tree, &["nodes", "edges", "version"])?;
    if field(tree, "version")?.as_u64().is_none() {
        return Err("Invalid plan tree".into());
    }
    let mut nodes = BTreeSet::new();
    for node in rows(tree, "nodes")? {
        let n = object(node, "plan node")?;
        known_fields(n, &["id", "title", "summary"])?;
        if string(n, "title")?.is_empty() || !nodes.insert(string(n, "id")?.to_owned()) {
            return Err("Invalid plan node".into());
        }
        if n.get("summary").is_some_and(|v| !v.is_string()) {
            return Err("Invalid plan summary".into());
        }
    }
    for edge in rows(tree, "edges")? {
        let e = object(edge, "plan edge")?;
        known_fields(e, &["from", "to"])?;
        if !nodes.contains(string(e, "from")?) || !nodes.contains(string(e, "to")?) {
            return Err("Invalid plan edge".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn chat() -> Value {
        json!({
            "version": 2, "id": "chat_abc_12345678", "title": "A / B",
            "createdAt": "2026-01-01", "updatedAt": "2026-01-02",
            "settings": {"model": {"provider": "openrouter", "id": "example/model"}},
            "messages": [
                {"role":"user","id":"msg_abc_12345678","content":"Explain https://example.com/a",
                 "timestamp":1},
                {"role":"assistant","id":"msg_abc_12345679","api":"openai-completions",
                 "provider":"openrouter","model":"example/model","usage":{},
                 "stopReason":"toolUse","timestamp":2,
                 "content":[{"type":"thinking","thinking":"First call a tool"},
                            {"type":"toolCall","id":"call_1","name":"read_graph","arguments":{}}]},
                {"role":"toolResult","id":"msg_abc_1234567a","toolCallId":"call_1",
                 "toolName":"read_graph","content":[{"type":"text","text":"A result"}],
                 "details":{},"isError":false,"timestamp":3},
                {"role":"assistant","id":"msg_abc_1234567b","api":"openai-completions",
                 "provider":"openrouter","model":"example/model","usage":{},
                 "stopReason":"stop","timestamp":4,
                 "content":[{"type":"text","text":"Here is the answer."}]}
            ],
            "tree":{"version":1,"nodes":[{"id":"a","title":"A"}],"edges":[]},
            "turns":[{"id":"turn-1","messageId":"msg_abc_1234567b","at":"2026-01-02",
                      "model":"openrouter:example/model","steps":[]}]
        })
    }

    fn payload(chat: &Value) -> Payload {
        [(
            "chats/chat_abc_12345678.json".into(),
            serde_json::to_vec(chat).unwrap(),
        )]
        .into_iter()
        .collect()
    }

    #[test]
    fn accepts_online_text_and_tool_history_without_legacy_qa_restrictions() {
        let data = payload(&chat());
        assert!(validate(&data).is_ok());
        assert!(crate::learnharness_061::validate(&data).is_err());
    }

    #[test]
    fn accepts_upstream_chatgpt_plan_text_without_transferring_credentials() {
        // Upstream 0.7.0 records the logical plan provider as "chatgpt" and
        // uses the openai-responses API. OAuth state is in a separate private
        // profile file and is never part of this payload.
        let mut data = chat();
        data["settings"]["model"]["provider"] = json!("chatgpt");
        data["settings"]["model"]["id"] = json!("gpt-5");
        data["messages"][1]["provider"] = json!("chatgpt");
        data["messages"][1]["api"] = json!("openai-responses");
        data["messages"][3]["provider"] = json!("chatgpt");
        data["messages"][3]["api"] = json!("openai-responses");
        data["turns"][0]["model"] = json!("chatgpt:gpt-5");
        assert!(validate(&payload(&data)).is_ok());
        data["messages"][3]["api"] = json!("anthropic-messages");
        assert!(validate(&payload(&data)).is_err());
    }

    #[test]
    fn refuses_structured_secrets_and_media() {
        let mut data = chat();
        data["messages"][1]["content"][1]["arguments"] = json!({"apiKey":"private"});
        assert!(validate(&payload(&data)).is_err());
        data["messages"][1]["content"][1]["arguments"] = json!({});
        data["messages"][3]["content"] = json!([{"type":"image","data":"AA=="}]);
        assert!(validate(&payload(&data)).is_err());
    }

    #[test]
    fn parses_tagged_upstream_text_fixture_when_available() {
        // The tagged upstream source is downloaded only for local qualification.
        // CI without that ignored source still exercises the self-contained tests.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../build/qualification/learnharness-070/learnharness-0.7.0/tests/fixtures/golden-data/chats");
        let Ok(entries) = std::fs::read_dir(root) else {
            return;
        };
        let mut checked = 0;
        for entry in entries {
            let entry = entry.unwrap();
            let path = entry.path();
            let name = path.file_name().unwrap().to_string_lossy();
            let bytes = std::fs::read(&path).unwrap();
            let result = inspect_chat(&bytes, &format!("chats/{name}"));
            if name.contains("mv27rrra") {
                assert!(result.is_err(), "File tool paths must remain local");
            } else {
                result.unwrap();
            }
            checked += 1;
        }
        assert!(checked > 0);
    }
}
