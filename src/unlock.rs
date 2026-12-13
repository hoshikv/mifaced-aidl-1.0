use crate::logw;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_14_EnrollmentType as EnrollmentType;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_7_Feature as Feature;
use crate::mangled::_7_android_8_hardware_9_keymaster_17_HardwareAuthToken as HardwareAuthToken;
use crate::mangled::_7_android_8_hardware_9_keymaster_25_HardwareAuthenticatorType as HardwareAuthenticatorType;
use crate::mangled::_7_android_8_hardware_9_keymaster_9_Timestamp as Timestamp;
use crate::ta;
use std::os::raw::{c_char, c_int};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

unsafe extern "C" {
    fn __system_property_set(key: *const c_char, value: *const c_char) -> c_int;
}

/// Marble `libmiface.so` (`mifaced@1.0` HIDL) TA command IDs (`seccammil` / `seccammi`).
const CMD_ENROLL_START: u32 = 0x8002;
const CMD_ENROLL_END: u32 = 0x8003;
const CMD_AUTHENTICATE_START: u32 = 0x8004;
const CMD_AUTHENTICATE_END: u32 = 0x8005;
const CMD_PROCESS_FRAME: u32 = 0x8006;
const CMD_GENERATE_CHALLENGE: u32 = 0x8007;
const CMD_GET_AUTHENTICATOR_ID: u32 = 0x8008;
const CMD_GET_FEATURE: u32 = 0x8009;
const CMD_SET_FEATURE: u32 = 0x800a;
const CMD_ENUMERATE_ENROLLMENTS: u32 = 0x800b;
const CMD_SET_USER_ID_PATH: u32 = 0x800c;
const CMD_REMOVE_FACE_ID: u32 = 0x800d;
const CMD_SET_DETECT_AREA: u32 = 0x800f;
const CMD_SET_ENROLL_STEP: u32 = 0x8010;
const CMD_REVOKE_CHALLENGE: u32 = 0x8012;
const CMD_CLEAR_ALL_SFS: u32 = 0x8101;

const FRAME_MODE_ENROLL: u8 = 0x5e;
const FRAME_MODE_AUTH: u8 = 0xf5;
const DEFAULT_CHALLENGE_TIMEOUT_SEC: u32 = 60;

pub const ENROLL_START_OK: u32 = 0x778899;
pub const AUTHENTICATE_CONTINUE: u32 = 0x112233;
pub const AUTHENTICATE_RETRY: u32 = 0x223344;
pub const AUTHENTICATE_SUCCESS: u32 = 0x334455;
pub const AUTHENTICATE_END_OK: u32 = 0x112233;
pub const AUTHENTICATE_END_FAIL: u32 = 0x876543;
pub const FRAME_PROCESSING: u32 = 0x112233;
pub const FRAME_FINISHED: u32 = 0x445566;
const FAILED: u32 = 0xffffffff;
const MAX_ENROLLMENTS: usize = 64;

static SECURE_CAMERA: AtomicBool = AtomicBool::new(true);
static FRAME_MODE: AtomicU8 = AtomicU8::new(FRAME_MODE_AUTH);

fn i32_at(data: &[u8], offset: usize) -> Option<i32> {
    data.get(offset..offset + 4)?
        .try_into()
        .ok()
        .map(i32::from_le_bytes)
}

fn i64_at(data: &[u8], offset: usize) -> Option<i64> {
    data.get(offset..offset + 8)?
        .try_into()
        .ok()
        .map(i64::from_le_bytes)
}

fn success(response: &[u8]) -> bool {
    i32_at(response, 0) == Some(0)
}

fn feature_to_hidl(feature: Feature) -> u32 {
    match feature.0 {
        0 => 1, // REQUIRE_ATTENTION
        1 => 2, // REQUIRE_DIVERSE_POSES
        _ => 3, // DEBUG
    }
}

fn auth_token_bytes(token: &HardwareAuthToken) -> Option<[u8; 0x45]> {
    if token.mac.len() != 32 {
        return None;
    }
    let mut out = [0u8; 0x45];
    out[1..9].copy_from_slice(&token.challenge.to_le_bytes());
    out[9..17].copy_from_slice(&token.userId.to_le_bytes());
    out[17..25].copy_from_slice(&token.authenticatorId.to_le_bytes());
    out[25..29].copy_from_slice(&(token.authenticatorType.0 as i32).to_le_bytes());
    out[29..37].copy_from_slice(&token.timestamp.milliSeconds.to_le_bytes());
    out[37..69].copy_from_slice(&token.mac);
    Some(out)
}

fn auth_token_from_bytes(data: &[u8]) -> Option<HardwareAuthToken> {
    if data.len() < 0x45 {
        return None;
    }
    Some(HardwareAuthToken {
        challenge: i64_at(data, 1)?,
        userId: i64_at(data, 9)?,
        authenticatorId: i64_at(data, 17)?,
        authenticatorType: HardwareAuthenticatorType(i32_at(data, 25)?),
        timestamp: Timestamp {
            milliSeconds: i64_at(data, 29)?,
        },
        mac: data[37..69].to_vec(),
    })
}

pub fn init() -> bool {
    ta::init()
}

pub fn ready() -> bool {
    ta::ready()
}

/// `MiFaceUtils::setUser_id_path(user_id, path, path_len)` -> `0x800c`.
pub fn set_active_user(_sensor_id: i32, user_id: i32) -> bool {
    let path = format!("/data/vendor_de/{user_id}/facedata");
    let bytes = path.as_bytes();
    if bytes.len() > ta::REQUEST_SIZE - 12 {
        return false;
    }
    let Some(response) = ta::command(CMD_SET_USER_ID_PATH, |request| {
        request[4..8].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
        request[8..12].copy_from_slice(&user_id.to_le_bytes());
        request[12..12 + bytes.len()].copy_from_slice(bytes);
    }) else {
        return false;
    };
    success(&response)
}

pub fn update_secure_camera_property() {
    let value = if SECURE_CAMERA.load(Ordering::Relaxed) {
        c"true"
    } else {
        c"false"
    };
    unsafe {
        __system_property_set(
            c"persist.vendor.security.securecamera".as_ptr(),
            value.as_ptr(),
        );
    }
}

pub fn is_secure_camera() -> bool {
    SECURE_CAMERA.load(Ordering::Relaxed)
}

/// `MiFaceUtils::generateChallenge(&challenge, timeout)` -> `0x8007`.
pub fn generate_challenge() -> Option<i64> {
    let response = ta::command(CMD_GENERATE_CHALLENGE, |request| {
        request[8..12].copy_from_slice(&DEFAULT_CHALLENGE_TIMEOUT_SEC.to_le_bytes());
    })?;
    if !success(&response) {
        return None;
    }
    i64_at(&response, 8)
}

/// `MiFaceUtils::revokeChallenge()` -> `0x8012`.
pub fn revoke_challenge(challenge: i64) -> i64 {
    let Some(response) = ta::command(CMD_REVOKE_CHALLENGE, |_| {}) else {
        return 0;
    };
    if success(&response) {
        challenge
    } else {
        0
    }
}

/// `MiFaceUtils::enumerateFaceIds()` -> `0x800b`.
pub fn enrolled_faces() -> i32 {
    let Some(response) = ta::command(CMD_ENUMERATE_ENROLLMENTS, |_| {}) else {
        return 0;
    };
    if !success(&response) {
        return 0;
    }
    i32_at(&response, 4).unwrap_or(0)
}

pub fn enumerate_enrollments() -> Vec<i32> {
    let Some(response) = ta::command(CMD_ENUMERATE_ENROLLMENTS, |_| {}) else {
        return Vec::new();
    };
    if !success(&response) {
        return Vec::new();
    }
    let count = i32_at(&response, 4)
        .unwrap_or(0)
        .clamp(0, MAX_ENROLLMENTS as i32) as usize;
    (0..count)
        .filter_map(|index| i32_at(&response, 8 + index * 4))
        .collect()
}

/// `MiFaceUtils::remove_faceId(face_id)` -> `0x800d`.
pub fn remove_enrollments(ids: &[i32]) -> bool {
    if ids.is_empty() {
        return true;
    }
    let mut all_ok = true;
    for &id in ids {
        let Some(response) = ta::command(CMD_REMOVE_FACE_ID, |request| {
            request[8..12].copy_from_slice(&(id as u32).to_le_bytes());
        }) else {
            all_ok = false;
            continue;
        };
        if !success(&response) {
            all_ok = false;
        }
    }
    all_ok
}

/// `MiFaceUtils::getFeature(feature, &enabled)` -> `0x8009`.
pub fn get_features() -> Vec<Feature> {
    let mut out = Vec::new();
    for feature in [Feature::REQUIRE_ATTENTION, Feature::REQUIRE_DIVERSE_POSES] {
        let hidl_id = feature_to_hidl(feature);
        let Some(response) = ta::command(CMD_GET_FEATURE, |request| {
            request[8..12].copy_from_slice(&hidl_id.to_le_bytes());
        }) else {
            continue;
        };
        if success(&response) && i32_at(&response, 8).unwrap_or(0) != 0 {
            out.push(feature);
        }
    }
    out
}

/// `MiFaceUtils::setFeature(feature, enabled, hat)` -> `0x800a`.
pub fn set_feature(token: &HardwareAuthToken, feature: Feature, enabled: bool) -> bool {
    let Some(token) = auth_token_bytes(token) else {
        logw!("hardware auth token is not valid");
        return false;
    };
    let hidl_id = feature_to_hidl(feature);
    let Some(response) = ta::command(CMD_SET_FEATURE, |request| {
        request[8..12].copy_from_slice(&hidl_id.to_le_bytes());
        request[12..16].copy_from_slice(&(enabled as u32).to_le_bytes());
        request[16..16 + token.len()].copy_from_slice(&token);
    }) else {
        return false;
    };
    success(&response)
}

/// `MiFace::onImageAvailable()` -> `0x8006` (`req[8] = mode`, `req[0x410] = 0x7d000`).
pub fn process_frame_with_secure_fd(fd: i32) -> (u32, u32) {
    let mode = FRAME_MODE.load(Ordering::Relaxed);
    let Some(response) = ta::command_with_ion(CMD_PROCESS_FRAME, fd, ta::PREVIEW_BUFFER_SIZE, |req| {
        req[8] = mode;
    }) else {
        return (FRAME_PROCESSING, 0xffff8000);
    };
    match i32_at(&response, 0) {
        Some(0) => (
            FRAME_FINISHED,
            i32_at(&response, 8).unwrap_or(0) as u32,
        ),
        Some(_) => (
            FRAME_PROCESSING,
            i32_at(&response, 8).unwrap_or(0) as u32,
        ),
        None => (FRAME_PROCESSING, 0xffffffff),
    }
}

pub fn process_frame_with_no_secure(buffer: &mut [u8]) -> (u32, u32) {
    let mode = FRAME_MODE.load(Ordering::Relaxed);
    let Some(response) = ta::command_with_userspace_ion(CMD_PROCESS_FRAME, buffer, |req| {
        req[8] = mode;
    }) else {
        return (FRAME_PROCESSING, 0xffff8000);
    };
    match i32_at(&response, 0) {
        Some(0) => (
            FRAME_FINISHED,
            i32_at(&response, 8).unwrap_or(0) as u32,
        ),
        Some(_) => (
            FRAME_PROCESSING,
            i32_at(&response, 8).unwrap_or(0) as u32,
        ),
        None => (FRAME_PROCESSING, 0xffffffff),
    }
}

/// `MiFaceUtils::enroll_start(feature_mask, hat, 0x45)` -> `0x8002`.
pub fn enroll_start(
    token: &HardwareAuthToken,
    _enrollment_type: EnrollmentType,
    features: &[Feature],
) -> u32 {
    let Some(token) = auth_token_bytes(token) else {
        logw!("hardware auth token is not valid");
        return 2;
    };
    FRAME_MODE.store(FRAME_MODE_ENROLL, Ordering::Relaxed);
    let mut feature_mask = 0u32;
    for f in features {
        feature_mask |= 1u32 << feature_to_hidl(*f);
    }
    let Some(response) = ta::command(CMD_ENROLL_START, |request| {
        request[8..12].copy_from_slice(&feature_mask.to_le_bytes());
        request[12..12 + token.len()].copy_from_slice(&token);
    }) else {
        return FAILED;
    };
    if success(&response) {
        ENROLL_START_OK
    } else {
        i32_at(&response, 0).unwrap_or(-1) as u32
    }
}

/// `MiFaceUtils::enroll_end(&device_id, &face_id, &extra)` -> `0x8003`.
pub fn enroll_end() -> i32 {
    let Some(response) = ta::command(CMD_ENROLL_END, |_| {}) else {
        return AUTHENTICATE_END_FAIL as i32;
    };
    if !success(&response) {
        return AUTHENTICATE_END_FAIL as i32;
    }
    i32_at(&response, 16).unwrap_or(AUTHENTICATE_END_FAIL as i32)
}

/// `MiFaceUtils::authenticate_start(operation_id)` -> `0x8004`.
pub fn authenticate_start() -> (u32, u32) {
    authenticate_start_with_op(0)
}

pub fn authenticate_start_with_op(operation_id: u64) -> (u32, u32) {
    FRAME_MODE.store(FRAME_MODE_AUTH, Ordering::Relaxed);
    let Some(response) = ta::command(CMD_AUTHENTICATE_START, |request| {
        request[8..16].copy_from_slice(&operation_id.to_le_bytes());
    }) else {
        return (FAILED, 0);
    };
    match i32_at(&response, 0) {
        Some(0) => (AUTHENTICATE_CONTINUE, 0),
        Some(3) => (
            AUTHENTICATE_SUCCESS,
            i32_at(&response, 8).unwrap_or(0) as u32,
        ),
        Some(4) => (AUTHENTICATE_RETRY, 0),
        _ => (FAILED, 0),
    }
}

/// `MiFaceUtils::authenticate_end(&face_id, hat[69])` -> `0x8005`.
pub fn authenticate_end() -> (u32, i32, Option<HardwareAuthToken>) {
    let Some(response) = ta::command(CMD_AUTHENTICATE_END, |_| {}) else {
        return (AUTHENTICATE_END_FAIL, 0, None);
    };
    if !success(&response) {
        return (AUTHENTICATE_END_FAIL, 0, None);
    }
    let enrollment_id = i32_at(&response, 8).unwrap_or(0);
    let token = response
        .get(0x13..0x13 + 0x45)
        .and_then(auth_token_from_bytes);
    (AUTHENTICATE_END_OK, enrollment_id, token)
}

/// `MiFaceUtils::getAuthenticatorId(&id)` -> `0x8008`.
pub fn authenticator_id() -> i64 {
    let Some(response) = ta::command(CMD_GET_AUTHENTICATOR_ID, |_| {}) else {
        return 0;
    };
    if !success(&response) {
        return 0;
    }
    i64_at(&response, 8).unwrap_or(0)
}

/// Marble HIDL TA has no separate invalidateAuthenticatorId command; returns current authenticator ID.
pub fn invalidate_authenticator_id() -> i64 {
    authenticator_id()
}

/// Marble HIDL TA tracks lockout in `MiFace` userspace; HAT verification succeeds when token is well-formed.
pub fn reset_lockout(token: &HardwareAuthToken) -> bool {
    auth_token_bytes(token).is_some()
}

/// `MiFaceUtils::setDetectArea(type, left, top, right, bottom)` -> `0x800f`.
#[allow(dead_code)]
pub fn set_detect_area(area_type: u32, left: u32, top: u32, right: u32, bottom: u32) -> bool {
    let Some(response) = ta::command(CMD_SET_DETECT_AREA, |request| {
        request[8..12].copy_from_slice(&area_type.to_le_bytes());
        request[12..16].copy_from_slice(&left.to_le_bytes());
        request[16..20].copy_from_slice(&top.to_le_bytes());
        request[20..24].copy_from_slice(&right.to_le_bytes());
        request[24..28].copy_from_slice(&bottom.to_le_bytes());
    }) else {
        return false;
    };
    success(&response)
}

/// `MiFaceUtils::setEnrollStep(step)` -> `0x8010`.
#[allow(dead_code)]
pub fn set_enroll_step(step: u32) -> bool {
    let Some(response) = ta::command(CMD_SET_ENROLL_STEP, |request| {
        request[8..12].copy_from_slice(&step.to_le_bytes());
    }) else {
        return false;
    };
    success(&response)
}

/// `MiFaceUtils::clearAllSfs()` -> `0x8101`.
#[allow(dead_code)]
pub fn clear_all_sfs() -> bool {
    let Some(response) = ta::command(CMD_CLEAR_ALL_SFS, |_| {}) else {
        return false;
    };
    success(&response)
}
