use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr;

use napi::bindgen_prelude::*;
use napi::sys::{
    self, napi_create_array_with_length, napi_create_double, napi_create_int32, napi_create_int64,
    napi_create_object, napi_create_string_utf8, napi_env, napi_get_boolean, napi_get_null,
    napi_get_property, napi_get_property_names, napi_set_element, napi_set_property, napi_status,
    napi_typeof, napi_value, napi_valuetype,
};
use napi::{Env, JsUnknown, NapiValue};
use napi_derive::napi;

use heroprotocol::{
    Error as HeroError, EventFilter, ReplayArchive as RustReplayArchive, Result as HeroResult,
    ValueSink, ATTRIBUTES_EVENTS, DETAILS, FILES, GAME_EVENTS, HEADER, INITDATA, MESSAGE_EVENTS,
    TRACKER_EVENTS,
};

const JS_MAX_SAFE_INT: i128 = 9_007_199_254_740_991;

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

#[inline]
fn check_napi(status: napi_status) -> HeroResult<()> {
    if status == sys::Status::napi_ok {
        Ok(())
    } else {
        Err(HeroError::Corrupted(format!("napi error status: {status}")))
    }
}

struct NapiSink {
    env: napi_env,
    null_val: napi_value,
    true_val: napi_value,
    false_val: napi_value,
    key_cache: HashMap<(*const u8, usize), napi_value>,
}

impl NapiSink {
    fn new(env: &Env) -> HeroResult<Self> {
        let raw = env.raw();
        let mut null_val = ptr::null_mut();
        let mut true_val = ptr::null_mut();
        let mut false_val = ptr::null_mut();
        unsafe {
            check_napi(napi_get_null(raw, &mut null_val))?;
            check_napi(napi_get_boolean(raw, true, &mut true_val))?;
            check_napi(napi_get_boolean(raw, false, &mut false_val))?;
        }
        Ok(Self {
            env: raw,
            null_val,
            true_val,
            false_val,
            key_cache: HashMap::with_capacity(128),
        })
    }

    #[inline]
    fn get_or_create_key(&mut self, key: &'static str) -> HeroResult<napi_value> {
        let id = (key.as_ptr(), key.len());
        if let Some(&cached) = self.key_cache.get(&id) {
            return Ok(cached);
        }
        let mut js_key = ptr::null_mut();
        unsafe {
            check_napi(napi_create_string_utf8(
                self.env,
                key.as_ptr().cast(),
                key.len(),
                &mut js_key,
            ))?;
        }
        self.key_cache.insert(id, js_key);
        Ok(js_key)
    }

    #[inline]
    fn create_str(&self, s: &str) -> HeroResult<napi_value> {
        let mut out = ptr::null_mut();
        unsafe {
            check_napi(napi_create_string_utf8(
                self.env,
                s.as_ptr().cast(),
                s.len(),
                &mut out,
            ))?;
        }
        Ok(out)
    }

    #[inline]
    fn into_js_unknown(env: &Env, val: napi_value) -> Result<JsUnknown> {
        unsafe { JsUnknown::from_raw(env.raw(), val) }
    }
}

impl ValueSink for NapiSink {
    type Value = napi_value;
    type Array = napi_value;
    type Object = napi_value;

    #[inline]
    fn null(&mut self) -> HeroResult<napi_value> {
        Ok(self.null_val)
    }

    #[inline]
    fn bool(&mut self, v: bool) -> HeroResult<napi_value> {
        Ok(if v { self.true_val } else { self.false_val })
    }

    #[inline]
    fn int(&mut self, v: i128) -> HeroResult<napi_value> {
        let mut out = ptr::null_mut();
        unsafe {
            if v >= i32::MIN as i128 && v <= i32::MAX as i128 {
                check_napi(napi_create_int32(self.env, v as i32, &mut out))?;
            } else if (-JS_MAX_SAFE_INT..=JS_MAX_SAFE_INT).contains(&v) {
                check_napi(napi_create_int64(self.env, v as i64, &mut out))?;
            } else {
                check_napi(napi_create_double(self.env, v as f64, &mut out))?;
            }
        }
        Ok(out)
    }

    #[inline]
    fn f32(&mut self, v: f32) -> HeroResult<napi_value> {
        self.f64(v as f64)
    }

    #[inline]
    fn f64(&mut self, v: f64) -> HeroResult<napi_value> {
        let mut out = ptr::null_mut();
        unsafe {
            check_napi(napi_create_double(self.env, v, &mut out))?;
        }
        Ok(out)
    }

    #[inline]
    fn str(&mut self, s: &str) -> HeroResult<napi_value> {
        self.create_str(s)
    }

    #[inline]
    fn bytes_lossy(&mut self, b: &[u8]) -> HeroResult<napi_value> {
        if let Ok(s) = std::str::from_utf8(b) {
            self.create_str(s)
        } else {
            let owned = String::from_utf8_lossy(b);
            self.create_str(&owned)
        }
    }

    #[inline]
    fn new_array(&mut self, len: usize) -> HeroResult<napi_value> {
        let mut arr = ptr::null_mut();
        unsafe {
            check_napi(napi_create_array_with_length(self.env, len, &mut arr))?;
        }
        Ok(arr)
    }

    #[inline]
    fn array_set(&mut self, arr: &mut napi_value, idx: usize, val: napi_value) -> HeroResult<()> {
        unsafe { check_napi(napi_set_element(self.env, *arr, idx as u32, val)) }
    }

    #[inline]
    fn finish_array(&mut self, arr: napi_value) -> HeroResult<napi_value> {
        Ok(arr)
    }

    #[inline]
    fn new_object(&mut self, _capacity: usize) -> HeroResult<napi_value> {
        let mut obj = ptr::null_mut();
        unsafe {
            check_napi(napi_create_object(self.env, &mut obj))?;
        }
        Ok(obj)
    }

    #[inline]
    fn object_insert(
        &mut self,
        obj: &mut napi_value,
        key: &'static str,
        val: napi_value,
    ) -> HeroResult<()> {
        let js_key = self.get_or_create_key(key)?;
        unsafe { check_napi(napi_set_property(self.env, *obj, js_key, val)) }
    }

    #[inline]
    fn object_insert_dynamic(
        &mut self,
        obj: &mut napi_value,
        key: &str,
        val: napi_value,
    ) -> HeroResult<()> {
        let js_key = self.create_str(key)?;
        unsafe { check_napi(napi_set_property(self.env, *obj, js_key, val)) }
    }

    fn object_extend(&mut self, obj: &mut napi_value, parent: napi_value) -> HeroResult<bool> {
        unsafe {
            let mut ty: napi_valuetype = 0;
            check_napi(napi_typeof(self.env, parent, &mut ty))?;
            if ty != sys::ValueType::napi_object {
                return Ok(false);
            }
            let mut keys = ptr::null_mut();
            check_napi(napi_get_property_names(self.env, parent, &mut keys))?;
            let mut len: u32 = 0;
            check_napi(sys::napi_get_array_length(self.env, keys, &mut len))?;
            for i in 0..len {
                let mut key = ptr::null_mut();
                let mut val = ptr::null_mut();
                check_napi(sys::napi_get_element(self.env, keys, i, &mut key))?;
                check_napi(napi_get_property(self.env, parent, key, &mut val))?;
                check_napi(napi_set_property(self.env, *obj, key, val))?;
            }
        }
        Ok(true)
    }

    #[inline]
    fn finish_object(&mut self, obj: napi_value) -> HeroResult<napi_value> {
        Ok(obj)
    }

    #[inline]
    fn append_event_meta(
        &mut self,
        event: &mut napi_value,
        name: &'static str,
        event_id: u64,
        gameloop: u64,
        userid: Option<napi_value>,
        bits: u64,
    ) -> HeroResult<()> {
        let name_val = self.create_str(name)?;
        let id_val = self.int(event_id as i128)?;
        let loop_val = self.int(gameloop as i128)?;
        let bits_val = self.int(bits as i128)?;
        self.object_insert(event, "_event", name_val)?;
        self.object_insert(event, "_eventid", id_val)?;
        self.object_insert(event, "_gameloop", loop_val)?;
        if let Some(uid) = userid {
            self.object_insert(event, "_userid", uid)?;
        }
        self.object_insert(event, "_bits", bits_val)?;
        Ok(())
    }
}

#[napi(object)]
pub struct OpenOptions {
    pub allow_unknown_build: Option<bool>,
}

#[napi(object)]
pub struct GetOptions {
    pub events: Option<Vec<String>>,
    pub event_ids: Option<Vec<u32>>,
    pub allow_unknown_build: Option<bool>,
}

#[napi(object)]
pub struct PartRequest {
    pub part: String,
    pub options: Option<GetOptions>,
}

fn build_filter<'a>(
    options: &'a Option<GetOptions>,
    name_refs: &'a mut Vec<&'a str>,
    id_vals: &'a mut Vec<u64>,
) -> Option<EventFilter<'a>> {
    let opts = options.as_ref()?;
    if opts.events.is_none() && opts.event_ids.is_none() {
        return None;
    }
    if let Some(ref events) = opts.events {
        name_refs.extend(events.iter().map(|s| s.as_str()));
    }
    if let Some(ref ids) = opts.event_ids {
        id_vals.extend(ids.iter().map(|&id| id as u64));
    }
    Some(EventFilter {
        names: (!name_refs.is_empty()).then_some(name_refs.as_slice()),
        ids: (!id_vals.is_empty()).then_some(id_vals.as_slice()),
    })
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
    pub fn open(path: String, options: Option<OpenOptions>) -> Result<Self> {
        let allow_unknown = options.and_then(|o| o.allow_unknown_build).unwrap_or(false);
        let inner = RustReplayArchive::open_with_options(&path, allow_unknown)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        Ok(Self { inner })
    }

    /// Parse a `.StormReplay` from an in-memory Node.js `Buffer`.
    #[napi(factory)]
    pub fn from_buffer(buffer: Buffer, options: Option<OpenOptions>) -> Result<Self> {
        let allow_unknown = options.and_then(|o| o.allow_unknown_build).unwrap_or(false);
        let inner = RustReplayArchive::from_bytes_with_options(buffer.to_vec(), allow_unknown)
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
        self.get(env, HEADER.to_string(), None)
    }

    /// Decode a supported replay section (`header`, `replay.details`, `replay.initdata`,
    /// `replay.game.events`, `replay.message.events`, `replay.tracker.events`,
    /// or `replay.attributes.events`), with optional event filtering.
    #[napi]
    pub fn get(&self, env: Env, part: String, options: Option<GetOptions>) -> Result<JsUnknown> {
        let mut sink = NapiSink::new(&env).map_err(|e| Error::from_reason(e.to_string()))?;
        let mut name_refs = Vec::new();
        let mut id_vals = Vec::new();
        let filter = build_filter(&options, &mut name_refs, &mut id_vals);
        let val = self
            .inner
            .get_filtered_with(&part, filter.as_ref(), &mut sink)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        NapiSink::into_js_unknown(&env, val)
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

    /// Decode multiple replay sections (or read raw MPQ files) in a single N-API call.
    #[napi]
    pub fn get_many(&self, env: Env, requests: Vec<PartRequest>) -> Result<JsUnknown> {
        let mut sink = NapiSink::new(&env).map_err(|e| Error::from_reason(e.to_string()))?;
        let mut out = sink
            .new_object(requests.len())
            .map_err(|e| Error::from_reason(e.to_string()))?;

        for req in requests {
            let is_parsed = FILES.contains(&req.part.as_str());
            if is_parsed {
                let mut name_refs = Vec::new();
                let mut id_vals = Vec::new();
                let filter = build_filter(&req.options, &mut name_refs, &mut id_vals);
                let val = self
                    .inner
                    .get_filtered_with(&req.part, filter.as_ref(), &mut sink)
                    .map_err(|e| Error::from_reason(e.to_string()))?;
                sink.object_insert_dynamic(&mut out, &req.part, val)
                    .map_err(|e| Error::from_reason(e.to_string()))?;
            } else {
                match self.inner.read_raw(&req.part) {
                    Ok(bytes) => {
                        let buf = Buffer::from(bytes);
                        let js_buf = unsafe { Buffer::to_napi_value(env.raw(), buf)? };
                        let js_key = sink
                            .create_str(&req.part)
                            .map_err(|e| Error::from_reason(e.to_string()))?;
                        unsafe {
                            check_napi(napi_set_property(env.raw(), out, js_key, js_buf))
                                .map_err(|e| Error::from_reason(e.to_string()))?;
                        }
                    }
                    Err(err) if err.to_string().starts_with("file not found") => {}
                    Err(err) => return Err(Error::from_reason(err.to_string())),
                }
            }
        }

        NapiSink::into_js_unknown(&env, out)
    }
}

/// Open a `.StormReplay` file and return a `ReplayArchive`.
#[napi]
pub fn open(path: String, options: Option<OpenOptions>) -> Result<ReplayArchive> {
    ReplayArchive::open(path, options)
}

/// Open a `.StormReplay` file and decode a single section.
#[napi]
pub fn get(
    env: Env,
    part: String,
    path: String,
    options: Option<GetOptions>,
) -> Result<JsUnknown> {
    let allow_unknown = options
        .as_ref()
        .and_then(|o| o.allow_unknown_build)
        .unwrap_or(false);
    let archive = RustReplayArchive::open_with_options(&path, allow_unknown)
        .map_err(|e| Error::from_reason(e.to_string()))?;
    let mut sink = NapiSink::new(&env).map_err(|e| Error::from_reason(e.to_string()))?;
    let mut name_refs = Vec::new();
    let mut id_vals = Vec::new();
    let filter = build_filter(&options, &mut name_refs, &mut id_vals);
    let val = archive
        .get_filtered_with(&part, filter.as_ref(), &mut sink)
        .map_err(|e| Error::from_reason(e.to_string()))?;
    NapiSink::into_js_unknown(&env, val)
}

// Keep unused import check quiet if c_void isn't needed.
const _: usize = std::mem::size_of::<*const c_void>();
