use std::ffi::c_void;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use super::xgameruntime::{HRESULT, S_OK};
use crate::{hle_export, HleModule};
use larp_core::Config;

#[derive(Clone, Debug)]
struct PresenceState {
    active: bool,
    details: String,
    state: String,
    rich_presence_id: String,
    scid: String,
    updated_at_unix: u64,
    raw_calls: u64,
    last_source: String,
}

impl Default for PresenceState {
    fn default() -> Self {
        Self {
            active: false,
            details: "ByteStalker00".to_string(),
            state: "Offline".to_string(),
            rich_presence_id: String::new(),
            scid: String::new(),
            updated_at_unix: now_unix(),
            raw_calls: 0,
            last_source: "init".to_string(),
        }
    }
}

static STATE: OnceLock<Mutex<PresenceState>> = OnceLock::new();
fn state() -> &'static Mutex<PresenceState> {
    STATE.get_or_init(|| Mutex::new(PresenceState::default()))
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn base_dir() -> PathBuf {
    if let Some(v) = std::env::var_os("LARP_PRESENCE_DIR") {
        return PathBuf::from(v);
    }
    if let Ok(cfg) = Config::load() {
        if let Ok(dir) = cfg.cache_subdir("presence") {
            return dir;
        }
    }
    std::env::temp_dir().join("larp-presence")
}

fn state_file_path() -> PathBuf {
    std::env::var_os("LARP_PRESENCE_STATE_FILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| base_dir().join("presence_state.json"))
}

fn log_file_path() -> PathBuf {
    std::env::var_os("LARP_PRESENCE_LOG_FILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| base_dir().join("presence_bridge.log"))
}

fn append_log(line: &str) {
    let path = log_file_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "[{}] {}", now_unix(), line);
    }
}

fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn write_state_file(st: &PresenceState) {
    let path = state_file_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let json = format!(
        "{{\n  \"source\": \"larp-hle-presence\",\n  \"service\": \"RichPresence\",\n  \"endpoint\": \"/users/xuid({{xuid}})/devices/current/titles/current\",\n  \"presence_state\": \"{}\",\n  \"details\": {},\n  \"state\": {},\n  \"rich_presence_id\": {},\n  \"scid\": {},\n  \"updated_at\": {},\n  \"raw_calls\": {},\n  \"last_source\": {}\n}}\n",
        if st.active { "active" } else { "inactive" },
        json_string(&st.details),
        json_string(&st.state),
        json_string(&st.rich_presence_id),
        json_string(&st.scid),
        st.updated_at_unix,
        st.raw_calls,
        json_string(&st.last_source),
    );
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, json).is_ok() {
        let _ = fs::rename(&tmp, &path);
    }
}

pub fn note_presence_active(active: bool, reason: &str) {
    let mut st = state().lock().expect("presence state poisoned");
    st.raw_calls += 1;
    st.updated_at_unix = now_unix();
    st.active = active;
    st.last_source = reason.to_string();
    st.state = if active {
        if st.state == "Offline" || st.state.is_empty() {
            "In Game".to_string()
        } else {
            st.state.clone()
        }
    } else {
        "Offline".to_string()
    };
    let line = format!(
        "note_presence_active active={active} reason={reason} state={:?} id={:?} scid={:?} calls={}",
        st.state, st.rich_presence_id, st.scid, st.raw_calls
    );
    tracing::info!(target: "presence", "{line}");
    append_log(&line);
    write_state_file(&st);
}

// Exported stubs (names observed in decompiled binary; signatures best-effort).
extern "system" fn XblPresenceSetPresenceAsync(
    _ctx: *mut c_void,
    is_active: u32,
    _rich_ids: *mut c_void,
    _async_block: *mut c_void,
) -> HRESULT {
    note_presence_active(is_active != 0, "XblPresenceSetPresenceAsync");
    S_OK
}

extern "system" fn XblPresenceGetPresenceAsync(
    _ctx: *mut c_void,
    xuid: u64,
    _async_block: *mut c_void,
) -> HRESULT {
    let line = format!("XblPresenceGetPresenceAsync called xuid={xuid}");
    tracing::info!(target: "presence", "{line}");
    append_log(&line);
    S_OK
}

extern "system" fn XblPresenceGetPresenceResult(_async_block: *mut c_void, _result: *mut c_void) -> HRESULT {
    let line = "XblPresenceGetPresenceResult called".to_string();
    tracing::info!(target: "presence", "{line}");
    append_log(&line);
    S_OK
}

pub(crate) fn module() -> HleModule {
    HleModule {
        name: "presence",
        dlls: &["libhttpclient.gdk.dll", "microsoft.xbox.services.*", "xboxservices.dll"],
        exports: vec![
            hle_export!(XblPresenceSetPresenceAsync),
            hle_export!(XblPresenceGetPresenceAsync),
            hle_export!(XblPresenceGetPresenceResult),
        ],
    }
}
