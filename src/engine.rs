use crate::{logi, logw};
use std::ffi::{CStr, CString};
use std::fs;
use std::os::raw::{c_char, c_int, c_void};
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const WIDTH: i32 = 640;
const HEIGHT: i32 = 480;
const PIXEL_FORMAT_NV12: i32 = 2;
// Marble front camera sensorOrientation=270, portrait displayRotation=0 ->
// HyperOS Camera2Util.getImageAngle() = (720 - 270) % 360 = 90 -> FaceOrientation::RIGHT = 8.
const ORIENTATION_PORTRAIT_FRONT: i32 = 8;

const ST_LICENSE: &str = include_str!("st_license.txt");

const META_MAGIC: &[u8; 8] = b"STMFACE1";

// Android Face AcquiredInfo codes understood by ColorOS UI
pub const HINT_GOOD: u32 = 0;
pub const HINT_TOO_BRIGHT: u32 = 2;
pub const HINT_TOO_DARK: u32 = 3;
pub const HINT_TOO_CLOSE: u32 = 4;
pub const HINT_TOO_FAR: u32 = 5;
pub const HINT_FACE_TOO_HIGH: u32 = 6;
pub const HINT_FACE_TOO_LOW: u32 = 7;
pub const HINT_FACE_TOO_RIGHT: u32 = 8;
pub const HINT_FACE_TOO_LEFT: u32 = 9;
pub const HINT_NOT_DETECTED: u32 = 11;
pub const HINT_BLURRY: u32 = 12;

const LIB_SEARCH_PATHS: &[&str] = &[
    "/odm/lib64/libstfaceunlockocl.so",
    "/vendor/lib64/libstfaceunlockocl.so",
    "libstfaceunlockocl.so",
];

#[repr(C)]
struct StImage {
    data: *const u8,
    pixel_format: c_int,
    width: c_int,
    height: c_int,
    stride: c_int,
}

#[repr(C)]
struct StFaceIdInfo {
    face_id: c_int,
    image_count: c_int,
    reserved: [c_int; 2],
}

#[repr(C)]
struct StTemplateInfo {
    face_count: c_int,
    max_face_count: c_int,
    _pad: usize,
    face_infos: *const StFaceIdInfo,
}

type FnInitLicense = unsafe extern "C" fn(*const c_char) -> c_int;
type FnAuthInit = unsafe extern "C" fn(*const c_char, c_int) -> c_int;
type FnAuthDeinit = unsafe extern "C" fn() -> c_int;
type FnSetGpuPriority = unsafe extern "C" fn(c_int);
type FnSetOrientation = unsafe extern "C" fn(c_int) -> c_int;
type FnEnroll = unsafe extern "C" fn(*const StImage, c_int, *mut c_int) -> c_int;
type FnUnlock = unsafe extern "C" fn(*const StImage, c_int, *mut c_int, c_int) -> c_int;
type FnReset = unsafe extern "C" fn() -> c_int;
type FnDeleteFace = unsafe extern "C" fn(c_int) -> c_int;
type FnDeleteAllFace = unsafe extern "C" fn() -> c_int;
type FnGetTemplateInfo = unsafe extern "C" fn(*mut *mut StTemplateInfo) -> c_int;
type FnReleaseTemplateInfo = unsafe extern "C" fn(*mut StTemplateInfo);
type FnGetLastUnlockId = unsafe extern "C" fn(*mut c_int) -> c_int;
type FnGetVersion = unsafe extern "C" fn() -> *const c_char;

struct StApi {
    _handle: *mut c_void,
    init_license: FnInitLicense,
    auth_init: FnAuthInit,
    auth_deinit: FnAuthDeinit,
    set_gpu_priority: Option<FnSetGpuPriority>,
    set_orientation: FnSetOrientation,
    enroll: FnEnroll,
    unlock: FnUnlock,
    reset: FnReset,
    delete_face: FnDeleteFace,
    delete_all_face: FnDeleteAllFace,
    get_template_info: FnGetTemplateInfo,
    release_template_info: FnReleaseTemplateInfo,
    get_last_unlock_id: FnGetLastUnlockId,
    get_version: Option<FnGetVersion>,
}

unsafe impl Send for StApi {}

unsafe fn load_sym<T: Copy>(handle: *mut c_void, name: &CStr) -> Option<T> {
    let ptr = unsafe { libc::dlsym(handle, name.as_ptr()) };
    if ptr.is_null() {
        None
    } else {
        Some(unsafe { std::mem::transmute_copy(&ptr) })
    }
}

impl StApi {
    fn load() -> Option<Self> {
        let mut handle = ptr::null_mut();
        for path in LIB_SEARCH_PATHS {
            let Ok(cpath) = CString::new(*path) else {
                continue;
            };
            let h = unsafe { libc::dlopen(cpath.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
            if !h.is_null() {
                logi!("loaded SenseTime HyperOS face engine: {path}");
                handle = h;
                break;
            }
        }
        if handle.is_null() {
            let err = unsafe {
                let p = libc::dlerror();
                if p.is_null() {
                    "unknown".to_string()
                } else {
                    CStr::from_ptr(p).to_string_lossy().into_owned()
                }
            };
            logw!("failed to dlopen libstfaceunlockocl.so: {err}");
            return None;
        }
        unsafe {
            Some(Self {
                _handle: handle,
                init_license: load_sym(handle, c"st_face_init_license")?,
                auth_init: load_sym(handle, c"st_auth_init")?,
                auth_deinit: load_sym(handle, c"st_auth_deinit")?,
                set_gpu_priority: load_sym(handle, c"st_auth_set_gpu_priority"),
                set_orientation: load_sym(handle, c"st_auth_set_face_orientation")?,
                enroll: load_sym(handle, c"st_auth_enroll")?,
                unlock: load_sym(handle, c"st_auth_unlock")?,
                reset: load_sym(handle, c"st_auth_reset")?,
                delete_face: load_sym(handle, c"st_auth_delete_face")?,
                delete_all_face: load_sym(handle, c"st_auth_delete_all_face")?,
                get_template_info: load_sym(handle, c"st_auth_get_template_info")?,
                release_template_info: load_sym(handle, c"st_auth_release_template_info")?,
                get_last_unlock_id: load_sym(handle, c"st_auth_get_last_unlock_id")?,
                get_version: load_sym(handle, c"st_auth_get_version"),
            })
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveMode {
    Idle,
    Enrolling,
    Authenticating,
}

struct EngineState {
    api: Option<StApi>,
    license_ok: bool,
    initialized: bool,
    user_id: i32,
    storage_dir: PathBuf,
    authenticator_id: i64,
    features_mask: u32,
    active_challenge: i64,
    mode: ActiveMode,
    enrolled_face_id: Option<i32>,
    auth_op_id: u64,
    auth_matched_id: Option<i32>,
    auth_frame_count: u32,
    luma_buf: Vec<u8>,
}

impl Default for EngineState {
    fn default() -> Self {
        Self {
            api: None,
            license_ok: false,
            initialized: false,
            user_id: 0,
            storage_dir: PathBuf::from("/data/vendor_de/0/facedata"),
            authenticator_id: 0,
            features_mask: 0,
            active_challenge: 0,
            mode: ActiveMode::Idle,
            enrolled_face_id: None,
            auth_op_id: 0,
            auth_matched_id: None,
            auth_frame_count: 0,
            luma_buf: Vec::new(),
        }
    }
}

static ENGINE: Mutex<Option<EngineState>> = Mutex::new(None);

fn with_engine<R>(f: impl FnOnce(&mut EngineState) -> R) -> R {
    let mut guard = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
    let state = guard.get_or_insert_with(|| {
        let mut s = EngineState::default();
        s.storage_dir = resolve_storage_dir(0);
        s.load_meta();
        s.ensure_st_init();
        s
    });
    f(state)
}

fn resolve_storage_dir(user_id: i32) -> PathBuf {
    let primary = PathBuf::from(format!("/data/vendor_de/{user_id}/facedata"));
    if fs::create_dir_all(&primary).is_ok() {
        return primary;
    }
    let fallback = PathBuf::from(format!("/data/vendor/facedata/user_{user_id}"));
    let _ = fs::create_dir_all(&fallback);
    fallback
}

fn random_u64() -> u64 {
    let mut buf = [0u8; 8];
    if let Ok(mut f) = fs::File::open("/dev/urandom") {
        use std::io::Read;
        if f.read_exact(&mut buf).is_ok() {
            let v = u64::from_le_bytes(buf);
            if v != 0 {
                return v;
            }
        }
    }
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5a5a_1234_9876_abcd)
        | 1
}

/// Maps SenseTime `st_auth_enroll` / `st_auth_unlock` internal status codes
/// to Android Face AcquiredInfo hint codes understood by ColorOS UI.
fn map_st_status_to_hint(status: i32) -> u32 {
    match status {
        0 | 201 => HINT_GOOD,
        202 => HINT_GOOD, // enroll needs more frames
        1 => HINT_NOT_DETECTED,
        2 => HINT_TOO_BRIGHT,
        3 => HINT_TOO_DARK,
        4 => HINT_BLURRY,
        5 => HINT_TOO_CLOSE,
        6 => HINT_TOO_FAR,
        7 => HINT_FACE_TOO_HIGH,
        8 => HINT_FACE_TOO_LOW,
        9 => HINT_FACE_TOO_LEFT,
        10 => HINT_FACE_TOO_RIGHT,
        _ => HINT_NOT_DETECTED,
    }
}

impl EngineState {
    fn meta_path(&self) -> PathBuf {
        self.storage_dir.join("st_meta.bin")
    }

    fn load_meta(&mut self) {
        let Ok(bytes) = fs::read(self.meta_path()) else {
            return;
        };
        if bytes.len() < 20 || &bytes[0..8] != META_MAGIC {
            return;
        }
        self.authenticator_id = i64::from_le_bytes(bytes[8..16].try_into().unwrap());
        self.features_mask = u32::from_le_bytes(bytes[16..20].try_into().unwrap());
    }

    fn save_meta(&self) {
        let _ = fs::create_dir_all(&self.storage_dir);
        let mut out = Vec::with_capacity(20);
        out.extend_from_slice(META_MAGIC);
        out.extend_from_slice(&self.authenticator_id.to_le_bytes());
        out.extend_from_slice(&self.features_mask.to_le_bytes());
        let tmp = self.storage_dir.join("st_meta.bin.tmp");
        let dst = self.meta_path();
        if fs::write(&tmp, &out).is_ok() {
            let _ = fs::rename(&tmp, &dst);
        } else if let Err(e) = fs::write(&dst, &out) {
            logw!("engine save_meta failed path={}: {e}", Path::display(&dst));
        }
    }

    fn ensure_st_init(&mut self) -> bool {
        if self.api.is_none() {
            self.api = StApi::load();
        }
        let Some(api) = self.api.as_ref() else {
            return false;
        };
        if !self.license_ok {
            if let Ok(lic) = CString::new(ST_LICENSE) {
                let rc = unsafe { (api.init_license)(lic.as_ptr()) };
                logi!("st_face_init_license rc={rc}");
                if rc == 0 {
                    self.license_ok = true;
                } else {
                    logw!("st_face_init_license failed rc={rc}");
                    return false;
                }
            }
        }
        if !self.initialized {
            let _ = fs::create_dir_all(&self.storage_dir);
            let dir_str = self.storage_dir.to_string_lossy().into_owned();
            if let Ok(cdir) = CString::new(dir_str.as_str()) {
                if let Some(set_gpu) = api.set_gpu_priority {
                    unsafe { set_gpu(1) };
                }
                let rc = unsafe { (api.auth_init)(cdir.as_ptr(), 0) };
                let ver = api
                    .get_version
                    .and_then(|f| {
                        let p = unsafe { f() };
                        if p.is_null() {
                            None
                        } else {
                            Some(unsafe { CStr::from_ptr(p).to_string_lossy().into_owned() })
                        }
                    })
                    .unwrap_or_default();
                logi!("st_auth_init dir={dir_str} rc={rc} ver={ver}");
                if rc == 0 {
                    self.initialized = true;
                    let _ = unsafe { (api.set_orientation)(ORIENTATION_PORTRAIT_FRONT) };
                } else {
                    logw!("st_auth_init failed rc={rc}");
                    return false;
                }
            }
        }
        self.initialized
    }

    fn query_face_ids(&mut self) -> Vec<i32> {
        if !self.ensure_st_init() {
            return Vec::new();
        }
        let Some(api) = self.api.as_ref() else {
            return Vec::new();
        };
        let mut info_ptr: *mut StTemplateInfo = ptr::null_mut();
        let rc = unsafe { (api.get_template_info)(&mut info_ptr) };
        if rc != 0 || info_ptr.is_null() {
            return Vec::new();
        }
        let mut ids = Vec::new();
        unsafe {
            let info = &*info_ptr;
            let count = info.face_count.clamp(0, 16) as usize;
            if !info.face_infos.is_null() {
                for i in 0..count {
                    let entry = &*info.face_infos.add(i);
                    // HyperOS FaceUnlockManager maps 0-based SenseTime face_id -> 1-based Android faceId
                    ids.push(entry.face_id + 1);
                }
            }
            (api.release_template_info)(info_ptr);
        }
        ids
    }
}

pub fn init() -> bool {
    with_engine(|s| {
        let ok = s.ensure_st_init();
        let ids = s.query_face_ids();
        if !ids.is_empty() && s.authenticator_id == 0 {
            s.authenticator_id = (random_u64() & 0x7fff_ffff_ffff_ffff) as i64;
            s.save_meta();
        }
        logi!(
            "SenseTime HyperOS face engine ready={ok} user={} faces={:?}",
            s.user_id,
            ids
        );
        ok
    })
}

pub fn set_active_user(user_id: i32) -> bool {
    with_engine(|s| {
        if s.user_id == user_id && s.initialized {
            return true;
        }
        if s.initialized {
            if let Some(api) = s.api.as_ref() {
                let _ = unsafe { (api.auth_deinit)() };
            }
            s.initialized = false;
        }
        s.user_id = user_id;
        s.storage_dir = resolve_storage_dir(user_id);
        s.load_meta();
        s.ensure_st_init()
    })
}

pub fn generate_challenge() -> i64 {
    with_engine(|s| {
        let c = (random_u64() & 0x7fff_ffff_ffff_ffff) as i64;
        s.active_challenge = c;
        c
    })
}

pub fn revoke_challenge(challenge: i64) -> i64 {
    with_engine(|s| {
        s.active_challenge = 0;
        challenge
    })
}

pub fn enumerate_enrollments() -> Vec<i32> {
    with_engine(|s| s.query_face_ids())
}

pub fn enrolled_count() -> i32 {
    with_engine(|s| s.query_face_ids().len() as i32)
}

pub fn remove_enrollments(ids: &[i32]) -> bool {
    with_engine(|s| {
        if ids.is_empty() || !s.ensure_st_init() {
            return true;
        }
        let Some(api) = s.api.as_ref() else {
            return false;
        };
        for &id in ids {
            if id <= 0 {
                let rc = unsafe { (api.delete_all_face)() };
                logi!("st_auth_delete_all_face rc={rc}");
            } else {
                let st_id = id - 1;
                let rc = unsafe { (api.delete_face)(st_id) };
                logi!("st_auth_delete_face st_id={st_id} rc={rc}");
            }
        }
        if s.query_face_ids().is_empty() {
            s.authenticator_id = 0;
            s.save_meta();
        }
        true
    })
}

pub fn get_features_mask() -> u32 {
    with_engine(|s| s.features_mask)
}

pub fn set_feature_bit(bit: u32, enabled: bool) -> bool {
    with_engine(|s| {
        if enabled {
            s.features_mask |= 1u32 << bit;
        } else {
            s.features_mask &= !(1u32 << bit);
        }
        s.save_meta();
        true
    })
}

pub fn authenticator_id() -> i64 {
    with_engine(|s| {
        if s.query_face_ids().is_empty() {
            0
        } else {
            if s.authenticator_id == 0 {
                s.authenticator_id = (random_u64() & 0x7fff_ffff_ffff_ffff) as i64;
                s.save_meta();
            }
            s.authenticator_id
        }
    })
}

pub fn invalidate_authenticator_id() -> i64 {
    with_engine(|s| {
        if s.query_face_ids().is_empty() {
            s.authenticator_id = 0;
        } else {
            s.authenticator_id = (random_u64() & 0x7fff_ffff_ffff_ffff) as i64;
            s.save_meta();
        }
        s.authenticator_id
    })
}

pub fn enroll_start() -> bool {
    with_engine(|s| {
        if !s.ensure_st_init() {
            return false;
        }
        if let Some(api) = s.api.as_ref() {
            let _ = unsafe { (api.reset)() };
            let _ = unsafe { (api.set_orientation)(ORIENTATION_PORTRAIT_FRONT) };
        }
        s.mode = ActiveMode::Enrolling;
        s.enrolled_face_id = None;
        logi!("SenseTime enroll_start");
        true
    })
}

pub fn enroll_end() -> Option<i32> {
    with_engine(|s| {
        s.mode = ActiveMode::Idle;
        if let Some(api) = s.api.as_ref() {
            let _ = unsafe { (api.reset)() };
        }
        s.enrolled_face_id.take()
    })
}

pub fn authenticate_start(op_id: u64) -> bool {
    with_engine(|s| {
        if !s.ensure_st_init() {
            return false;
        }
        if s.query_face_ids().is_empty() {
            logw!("SenseTime authenticate_start: no enrolled faces");
            return false;
        }
        if let Some(api) = s.api.as_ref() {
            let _ = unsafe { (api.reset)() };
            let _ = unsafe { (api.set_orientation)(ORIENTATION_PORTRAIT_FRONT) };
        }
        s.mode = ActiveMode::Authenticating;
        s.auth_op_id = op_id;
        s.auth_matched_id = None;
        s.auth_frame_count = 0;
        logi!("SenseTime authenticate_start op_id={op_id}");
        true
    })
}

pub fn authenticate_end() -> Option<(i32, i64, i64, u64)> {
    with_engine(|s| {
        s.mode = ActiveMode::Idle;
        if let Some(api) = s.api.as_ref() {
            let _ = unsafe { (api.reset)() };
        }
        let id = s.auth_matched_id.take()?;
        Some((id, s.user_id as i64, s.authenticator_id, s.auth_op_id))
    })
}

/// Processes a non-secure 640x480 NV12 frame using HyperOS's SenseTime GPU engine.
/// Returns `(finished: bool, hint_code: u32)`.
pub fn process_frame(nv12: &[u8]) -> (bool, u32) {
    let expected = (WIDTH * HEIGHT * 3 / 2) as usize;
    if nv12.len() < expected {
        return (false, HINT_NOT_DETECTED);
    }
    let img = StImage {
        data: nv12.as_ptr(),
        pixel_format: PIXEL_FORMAT_NV12,
        width: WIDTH,
        height: HEIGHT,
        stride: WIDTH,
    };

    with_engine(|s| {
        if !s.initialized {
            return (false, HINT_NOT_DETECTED);
        }
        let Some(api) = s.api.as_ref() else {
            return (false, HINT_NOT_DETECTED);
        };
        match s.mode {
            ActiveMode::Enrolling => {
                let mut st_face_id: c_int = 0;
                let rc = unsafe { (api.enroll)(&img, 0, &mut st_face_id) };
                if rc == 0 || rc == 201 {
                    let android_id = st_face_id + 1;
                    if s.authenticator_id == 0 {
                        s.authenticator_id = (random_u64() & 0x7fff_ffff_ffff_ffff) as i64;
                        s.save_meta();
                    }
                    s.enrolled_face_id = Some(android_id);
                    logi!("SenseTime enroll complete face_id={android_id} rc={rc}");
                    (true, HINT_GOOD)
                } else {
                    (false, map_st_status_to_hint(rc))
                }
            }
            ActiveMode::Authenticating => {
                s.auth_frame_count = s.auth_frame_count.saturating_add(1);
                let y_len = (WIDTH * HEIGHT) as usize;
                let mut hist = [0u32; 256];
                let mut sum: u64 = 0;
                let mut cnt: u32 = 0;
                let mut idx = 0usize;
                while idx < y_len {
                    let v = nv12[idx];
                    hist[v as usize] += 1;
                    sum += v as u64;
                    cnt += 1;
                    idx += 16;
                }
                let avg_y = (sum / (cnt.max(1) as u64)) as u32;
                let (auth_img, boosted) = if avg_y > 0 && avg_y < 60 {
                    // Find ~p5 black floor and ~p98 highlight from sampled histogram
                    let lo_target = cnt / 20;
                    let hi_target = cnt - (cnt / 50).max(1);
                    let mut acc = 0u32;
                    let mut p5 = 0u8;
                    let mut p98 = 255u8;
                    let mut got_lo = false;
                    for (val, &c) in hist.iter().enumerate() {
                        acc += c;
                        if !got_lo && acc >= lo_target {
                            p5 = val as u8;
                            got_lo = true;
                        }
                        if acc >= hi_target {
                            p98 = val as u8;
                            break;
                        }
                    }
                    let span = (p98 as i32 - p5 as i32).max(12) as f32;
                    let gamma = if avg_y < 22 { 0.62f32 } else { 0.78f32 };
                    let mut lut = [0u8; 256];
                    for (i, out) in lut.iter_mut().enumerate() {
                        let norm = ((i as f32 - p5 as f32) / span).clamp(0.0, 1.0);
                        let lifted = 12.0 + norm.powf(gamma) * 218.0;
                        *out = lifted.clamp(0.0, 255.0) as u8;
                    }
                    s.luma_buf.resize(expected, 128);
                    for i in 0..y_len {
                        s.luma_buf[i] = lut[nv12[i] as usize];
                    }
                    s.luma_buf[y_len..expected].copy_from_slice(&nv12[y_len..expected]);
                    (
                        StImage {
                            data: s.luma_buf.as_ptr(),
                            pixel_format: PIXEL_FORMAT_NV12,
                            width: WIDTH,
                            height: HEIGHT,
                            stride: WIDTH,
                        },
                        true,
                    )
                } else {
                    (img, false)
                };
                let rc = unsafe { (api.unlock)(&auth_img, 0, ptr::null_mut(), 0) };
                if rc == 0 || rc == 201 {
                    let mut st_id: c_int = 0;
                    let id_rc = unsafe { (api.get_last_unlock_id)(&mut st_id) };
                    let android_id = if id_rc == 0 && st_id >= 0 {
                        st_id + 1
                    } else {
                        1
                    };
                    s.auth_matched_id = Some(android_id);
                    logi!("SenseTime auth matched face_id={android_id} rc={rc} avg_y={avg_y} boosted={boosted}");
                    (true, HINT_GOOD)
                } else {
                    if s.auth_frame_count == 1 || s.auth_frame_count % 8 == 0 {
                        logi!("SenseTime auth frame={} rc={rc} avg_y={avg_y} boosted={boosted}", s.auth_frame_count);
                    }
                    let hint = if avg_y < 16 {
                        HINT_TOO_DARK
                    } else {
                        map_st_status_to_hint(rc)
                    };
                    (false, hint)
                }
            }
            ActiveMode::Idle => (false, HINT_NOT_DETECTED),
        }
    })
}
