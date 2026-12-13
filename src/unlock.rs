use crate::engine;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_14_EnrollmentType as EnrollmentType;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_7_Feature as Feature;
use crate::mangled::_7_android_8_hardware_9_keymaster_17_HardwareAuthToken as HardwareAuthToken;
use crate::mangled::_7_android_8_hardware_9_keymaster_25_HardwareAuthenticatorType as HardwareAuthenticatorType;
use crate::mangled::_7_android_8_hardware_9_keymaster_9_Timestamp as Timestamp;
use std::os::raw::{c_char, c_int};
use std::time::{SystemTime, UNIX_EPOCH};

unsafe extern "C" {
    fn __system_property_set(key: *const c_char, value: *const c_char) -> c_int;
}

pub const ENROLL_START_OK: u32 = 0x778899;
pub const AUTHENTICATE_CONTINUE: u32 = 0x112233;
pub const AUTHENTICATE_RETRY: u32 = 0x223344;
pub const AUTHENTICATE_SUCCESS: u32 = 0x334455;
pub const AUTHENTICATE_END_OK: u32 = 0x112233;
pub const AUTHENTICATE_END_FAIL: u32 = 0x876543;
pub const FRAME_PROCESSING: u32 = 0x112233;
pub const FRAME_FINISHED: u32 = 0x445566;
const FAILED: u32 = 0xffffffff;

fn feature_bit(feature: Feature) -> u32 {
    match feature.0 {
        0 => 0, // REQUIRE_ATTENTION
        1 => 1, // REQUIRE_DIVERSE_POSES
        _ => 2,
    }
}

pub fn init() -> bool {
    engine::init()
}

pub fn ready() -> bool {
    true
}

pub fn set_active_user(_sensor_id: i32, user_id: i32) -> bool {
    engine::set_active_user(user_id)
}

pub fn update_secure_camera_property() {
    unsafe {
        __system_property_set(
            c"persist.vendor.security.securecamera".as_ptr(),
            c"false".as_ptr(),
        );
    }
}

/// Marble uses non-secure RGB front camera frames for userspace 2D face recognition.
pub fn is_secure_camera() -> bool {
    false
}

pub fn generate_challenge() -> Option<i64> {
    Some(engine::generate_challenge())
}

pub fn revoke_challenge(challenge: i64) -> i64 {
    engine::revoke_challenge(challenge)
}

pub fn enrolled_faces() -> i32 {
    engine::enrolled_count()
}

pub fn enumerate_enrollments() -> Vec<i32> {
    engine::enumerate_enrollments()
}

pub fn remove_enrollments(ids: &[i32]) -> bool {
    engine::remove_enrollments(ids)
}

pub fn get_features() -> Vec<Feature> {
    let mask = engine::get_features_mask();
    let mut out = Vec::new();
    if (mask & (1 << 0)) != 0 {
        out.push(Feature::REQUIRE_ATTENTION);
    }
    if (mask & (1 << 1)) != 0 {
        out.push(Feature::REQUIRE_DIVERSE_POSES);
    }
    out
}

pub fn set_feature(_token: &HardwareAuthToken, feature: Feature, enabled: bool) -> bool {
    engine::set_feature_bit(feature_bit(feature), enabled)
}

pub fn process_frame_with_secure_fd(_fd: i32) -> (u32, u32) {
    (FRAME_PROCESSING, engine::HINT_NOT_DETECTED)
}

pub fn process_frame_with_no_secure(buffer: &mut [u8]) -> (u32, u32) {
    let (finished, hint) = engine::process_frame(buffer);
    if finished {
        (FRAME_FINISHED, hint)
    } else {
        (FRAME_PROCESSING, hint)
    }
}

pub fn enroll_start(
    _token: &HardwareAuthToken,
    _enrollment_type: EnrollmentType,
    _features: &[Feature],
) -> u32 {
    if engine::enroll_start() {
        ENROLL_START_OK
    } else {
        FAILED
    }
}

pub fn enroll_end() -> i32 {
    engine::enroll_end().unwrap_or(AUTHENTICATE_END_FAIL as i32)
}

pub fn authenticate_start() -> (u32, u32) {
    if engine::authenticate_start(0) {
        (AUTHENTICATE_CONTINUE, 0)
    } else {
        (FAILED, 0)
    }
}

pub fn authenticate_end() -> (u32, i32, Option<HardwareAuthToken>) {
    let Some((face_id, user_id, auth_id, op_id)) = engine::authenticate_end() else {
        return (AUTHENTICATE_END_FAIL, 0, None);
    };
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let token = HardwareAuthToken {
        challenge: op_id as i64,
        userId: user_id,
        authenticatorId: auth_id,
        authenticatorType: HardwareAuthenticatorType::NONE,
        timestamp: Timestamp {
            milliSeconds: now_ms,
        },
        mac: vec![0u8; 32],
    };
    (AUTHENTICATE_END_OK, face_id, Some(token))
}

pub fn authenticator_id() -> i64 {
    engine::authenticator_id()
}

pub fn invalidate_authenticator_id() -> i64 {
    engine::invalidate_authenticator_id()
}

pub fn reset_lockout(_token: &HardwareAuthToken) -> bool {
    true
}
