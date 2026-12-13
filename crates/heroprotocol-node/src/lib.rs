use napi::bindgen_prelude::*;
use napi::{Env, JsUnknown};
use napi_derive::napi;
use serde_json::Value;

use heroprotocol::{
    ReplayArchive as RustReplayArchive, ATTRIBUTES_EVENTS, DETAILS, FILES, GAME_EVENTS, HEADER,
    INITDATA, MESSAGE_EVENTS, TRACKER_EVENTS,
};

const JS_MAX_SAFE_INT: i64 = 9_007_199_254_740_991;

#[napi(js_name = "HEADER")]
pub const NAPI_HEADER: &str = HEADER;

#[napi(js_name = "DETAILS")]
pub const NAPI_DETAILS: &str = DETAILS;

#[napi(js_name = "INITDATA")]
pub const NAPI_INITDATA: &str = INITDATA;

#[napi(js_name = "GAME_EVENTS")]
pub const NAPI_GAME_EVENTS: &str = GAME_EVENTS;

#[napi(js_name = "MESSAGE_EVENTS")]
pub const NAPI_MESSAGE_EVENTS: &str = MESSAGE_EVENTS;

#[napi(js_name = "TRACKER_EVENTS")]
pub const NAPI_TRACKER_EVENTS: &str = TRACKER_EVENTS;

#[napi(js_name = "ATTRIBUTES_EVENTS")]
pub const NAPI_ATTRIBUTES_EVENTS: &str = ATTRIBUTES_EVENTS;

#[napi]
pub fn files() -> Vec<&'static str> {
    FILES.to_vec()
}

fn json_to_napi(env: &Env, val: &Value) -> Result<JsUnknown> {
    match val {
        Value::Null => env.get_null().map(|v| v.into_unknown()),
        Value::Bool(b) => env.get_boolean(*b).map(|v| v.into_unknown()),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                if (-JS_MAX_SAFE_INT..=JS_MAX_SAFE_INT).contains(&i) {
                    return env.create_int64(i).map(|v| v.into_unknown());
                }
                return env.create_double(i as f64).map(|v| v.into_unknown());
            }
            if let Some(u) = n.as_u64() {
                if u <= JS_MAX_SAFE_INT as u64 {
                    return env.create_int64(u as i64).map(|v| v.into_unknown());
                }
                return env.create_double(u as f64).map(|v| v.into_unknown());
            }
            let f = n.as_f64().unwrap_or(0.0);
            env.create_double(f).map(|v| v.into_unknown())
        }
        Value::String(s) => env.create_string(s).map(|v| v.into_unknown()),
        Value::Array(arr) => {
            let mut js_arr = env.create_array_with_length(arr.len())?;
            for (idx, item) in arr.iter().enumerate() {
                let js_item = json_to_napi(env, item)?;
                js_arr.set_element(idx as u32, js_item)?;
            }
            Ok(js_arr.into_unknown())
        }
        Value::Object(map) => {
            let mut obj = env.create_object()?;
            for (k, v) in map {
                let js_val = json_to_napi(env, v)?;
                obj.set_named_property(k, js_val)?;
            }
            Ok(obj.into_unknown())
        }
    }
}

/// An opened `.StormReplay` archive bound to its matching protocol version.
#[napi]
pub struct ReplayArchive {
    inner: RustReplayArchive,
}

#[napi]
impl ReplayArchive {
    /// Open a `.StormReplay` file from disk.
    #[napi(factory)]
    pub fn open(path: String) -> Result<Self> {
        let inner = RustReplayArchive::open(&path)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        Ok(Self { inner })
    }

    /// Parse a `.StormReplay` from an in-memory Node.js `Buffer`.
    #[napi(factory)]
    pub fn from_buffer(buffer: Buffer) -> Result<Self> {
        let inner = RustReplayArchive::from_bytes(buffer.to_vec())
            .map_err(|e| Error::from_reason(e.to_string()))?;
        Ok(Self { inner })
    }

    /// Return the detected `baseBuild` protocol version.
    #[napi(getter)]
    pub fn base_build(&self) -> u32 {
        self.inner.base_build()
    }

    /// Return the decoded replay header.
    #[napi]
    pub fn header(&self, env: Env) -> Result<JsUnknown> {
        json_to_napi(&env, self.inner.header())
    }

    /// Decode a supported replay section (`header`, `replay.details`, `replay.initdata`,
    /// `replay.game.events`, `replay.message.events`, `replay.tracker.events`,
    /// or `replay.attributes.events`).
    #[napi]
    pub fn get(&self, env: Env, part: String) -> Result<JsUnknown> {
        let val = self
            .inner
            .get(&part)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        json_to_napi(&env, &val)
    }

    /// Read raw, undecoded bytes for any file inside the MPQ archive.
    #[napi]
    pub fn read_raw(&self, filename: String) -> Result<Buffer> {
        let bytes = self
            .inner
            .read_raw(&filename)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        Ok(Buffer::from(bytes))
    }
}

/// Open a `.StormReplay` file and return a `ReplayArchive`.
#[napi]
pub fn open(path: String) -> Result<ReplayArchive> {
    ReplayArchive::open(path)
}

/// Open a `.StormReplay` file and decode a single section.
#[napi]
pub fn get(env: Env, part: String, path: String) -> Result<JsUnknown> {
    let val = heroprotocol::get(&part, &path).map_err(|e| Error::from_reason(e.to_string()))?;
    json_to_napi(&env, &val)
}
