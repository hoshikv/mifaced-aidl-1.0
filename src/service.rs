use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_11_SensorProps as SensorProps;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_12_AcquiredInfo as AcquiredInfo;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_15_EnrollmentFrame as EnrollmentFrame;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_15_EnrollmentStage as EnrollmentStage;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_19_AuthenticationFrame as AuthenticationFrame;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_9_BaseFrame as BaseFrame;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_14_EnrollmentType as EnrollmentType;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_14_FaceSensorType as FaceSensorType;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_16_ISessionCallback as Cb;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_21_EnrollmentStageConfig as EnrollmentStageConfig;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_5_Error as Error;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_5_IFace as IFaceTrait;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_7_Feature as Feature;
use crate::mangled::_7_android_8_hardware_10_biometrics_4_face_8_ISession as SessionTrait;
use crate::mangled::_7_android_8_hardware_10_biometrics_6_common_11_CommonProps as CommonProps;
use crate::mangled::_7_android_8_hardware_10_biometrics_6_common_13_ComponentInfo as ComponentInfo;
use crate::mangled::_7_android_8_hardware_10_biometrics_6_common_14_SensorStrength as SensorStrength;
use crate::mangled::_7_android_8_hardware_10_biometrics_6_common_16_OperationContext as OperationContext;
use crate::mangled::_7_android_8_hardware_10_biometrics_6_common_19_ICancellationSignal as CancellationTrait;
use crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle as NativeHandle;
use crate::mangled::_7_android_8_hardware_9_keymaster_17_HardwareAuthToken as HardwareAuthToken;
use crate::unlock;
use crate::{camera, logd, logi, logw};
use binder::{
    BinderFeatures, Interface, Strong,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const SENSOR_ID: i32 = 8;
const VENDOR_STATE_MACHINE_ERROR: i32 = 0x7d1;
const VENDOR_CAMERA_ERROR: i32 = 0x7d4;
const ENROLL_TIMEOUT: Duration = Duration::from_secs(60);
const AUTHENTICATE_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, PartialEq, Eq)]
enum SessionState {
    Idle,
    Busy,
    Closed,
}

pub struct Face;

impl Face {
    pub fn new() -> Self {
        Self
    }

    pub fn init(&self) {
        if unlock::init() {
            logi!("Face init success");
        } else {
            logw!("Face init fail");
        }
    }
}

impl Interface for Face {}

impl IFaceTrait for Face {
    fn r#getSensorProps(&self) -> binder::Result<Vec<SensorProps>> {
        logd!("getSensorProps, max face num: 2");
        Ok(vec![SensorProps {
            commonProps: CommonProps {
                sensorId: SENSOR_ID,
                sensorStrength: SensorStrength::CONVENIENCE,
                maxEnrollmentsPerUser: 2,
                componentInfo: vec![
                    ComponentInfo {
                        componentId: "mi_front_sensor".into(),
                        hardwareVersion: "mi-front".into(),
                        firmwareVersion: "1.0.0".into(),
                        serialNumber: "00000001".into(),
                        softwareVersion: String::new(),
                    },
                    ComponentInfo {
                        componentId: "mi_face_algo".into(),
                        hardwareVersion: String::new(),
                        firmwareVersion: String::new(),
                        serialNumber: String::new(),
                        softwareVersion: "3.0.0".into(),
                    },
                ],
            },
            sensorType: FaceSensorType::RGB,
            halControlsPreview: true,
            previewDisplayId: 0,
            enrollPreviewWidth: 480,
            enrollPreviewHeight: 640,
            enrollTranslationX: 100.0,
            enrollTranslationY: 50.0,
            enrollPreviewScale: 1.0,
            supportsDetectInteraction: false,
        }])
    }

    fn r#createSession(
        &self,
        sensor_id: i32,
        user_id: i32,
        callback: &Strong<dyn Cb>,
    ) -> binder::Result<Strong<dyn SessionTrait>> {
        logi!("createSession sensor={sensor_id} user={user_id}");
        if !unlock::set_active_user(sensor_id, user_id) {
            logw!("set_active_user failed");
        }
        logi!("secure_camera={}", unlock::is_secure_camera());
        unlock::update_secure_camera_property();
        Ok(crate::ISession::BnSession::new_binder(
            Session::new(callback.clone()),
            BinderFeatures::default(),
        ))
    }
}

struct Session {
    callback: Strong<dyn Cb>,
    state: Arc<Mutex<SessionState>>,
}

impl Session {
    fn new(callback: Strong<dyn Cb>) -> Self {
        Self {
            callback,
            state: Arc::new(Mutex::new(SessionState::Idle)),
        }
    }

    fn begin(&self, operation: &str) -> bool {
        for attempt in 0..6 {
            {
                let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
                if *state == SessionState::Idle {
                    *state = SessionState::Busy;
                    return true;
                }
                if *state == SessionState::Closed {
                    return false;
                }
            }
            logd!(
                "{operation}: current state is not IDLE, retry {}th",
                attempt + 1
            );
            thread::sleep(Duration::from_millis(150 * (attempt + 1)));
        }
        false
    }

    fn restore(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if *state != SessionState::Closed {
            *state = SessionState::Idle;
        }
    }

    fn on_error(&self, error: Error, vendor_code: i32) {
        if let Err(e) = self.callback.r#onError(error, vendor_code) {
            logw!("onError callback failed: {e:?}");
        }
    }

    fn signal(&self, cancel: Arc<AtomicBool>) -> Strong<dyn CancellationTrait> {
        crate::ICancellationSignal::BnCancellationSignal::new_binder(
            CancellationSignal { cancel },
            BinderFeatures::default(),
        )
    }
}


fn restore_shared(state: &Arc<Mutex<SessionState>>) {
    let mut state = state.lock().unwrap_or_else(|e| e.into_inner());
    if *state != SessionState::Closed {
        *state = SessionState::Idle;
    }
}

fn notify_error(callback: &Strong<dyn Cb>, error: Error, vendor_code: i32) {
    if let Err(e) = callback.r#onError(error, vendor_code) {
        logw!("onError callback failed: {e:?}");
    }
}

fn notify_enroll_progress(callback: &Strong<dyn Cb>, enrollment_id: i32, remaining: i32) {
    if let Err(e) = callback.r#onEnrollmentProgress(enrollment_id, remaining) {
        logw!("onEnrollmentProgress({remaining}) callback failed: {e:?}");
    }
}

fn base_frame(info: u32) -> BaseFrame {
    let acquired = match info {
        2 => AcquiredInfo::TOO_BRIGHT,
        3 => AcquiredInfo::TOO_DARK,
        11 => AcquiredInfo::NOT_DETECTED,
        _ => AcquiredInfo::VENDOR,
    };
    BaseFrame {
        acquiredInfo: acquired,
        vendorCode: if acquired == AcquiredInfo::VENDOR {
            info as i32
        } else {
            0
        },
        pan: 0.0,
        tilt: 0.0,
        distance: 0.0,
        isCancellable: true,
    }
}

// Settings/ColorOS understands the help codes below directly as `acquiredInfo`.
// The SenseTime engine reports its own vendor info codes, which the OPlus
// framework maps to helpCode = vendorCode + 1000 and then ignores, so map them
// onto codes the ColorOS enrollment UI has strings for. Unknown codes fall back
// to the generic "keep your face in the frame" tip.
const OPLUS_ENROLL_TIP: i8 = 11;

fn oplus_help_code(info: u32) -> i8 {
    match info as i32 {
        1..=9 | 11 | 12 | 14 | 21 | 101 | 104 | 112..=115 | 119 => info as i8,
        _ => OPLUS_ENROLL_TIP,
    }
}

fn enrollment_frame(info: u32) -> EnrollmentFrame {
    EnrollmentFrame {
        cell: None,
        stage: EnrollmentStage::FIRST_FRAME_RECEIVED,
        data: BaseFrame {
            acquiredInfo: AcquiredInfo(oplus_help_code(info)),
            vendorCode: info as i32,
            pan: 0.0,
            tilt: 0.0,
            distance: 0.0,
            isCancellable: true,
        },
    }
}

fn authentication_frame(info: u32) -> AuthenticationFrame {
    AuthenticationFrame {
        data: base_frame(info),
    }
}

static PREVIEW_HOLD: Mutex<Option<(Arc<AtomicBool>, thread::JoinHandle<()>)>> = Mutex::new(None);

fn stop_preview_hold() {
    let prev = PREVIEW_HOLD
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take();
    if let Some((stop, handle)) = prev {
        stop.store(true, Ordering::SeqCst);
        camera::wake();
        let _ = handle.join();
    }
}

fn start_preview_hold(camera: camera::Camera) {
    stop_preview_hold();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_bg = Arc::clone(&stop);
    if let Ok(handle) = thread::Builder::new()
        .name("face-preview-hold".into())
        .spawn(move || {
            let hold_deadline = Instant::now() + Duration::from_millis(2500);
            while Instant::now() < hold_deadline
                && !stop_bg.load(Ordering::SeqCst)
                && camera::camera_error() == 0
            {
                let wake = (Instant::now() + Duration::from_millis(50)).min(hold_deadline);
                let _ = camera::wait_frame(wake);
                while let Some(img) = camera.acquire_latest() {
                    camera.delete_image(img);
                }
            }
            drop(camera);
        })
    {
        *PREVIEW_HOLD.lock().unwrap_or_else(|e| e.into_inner()) = Some((stop, handle));
    }
}

fn run_enroll(
    callback: Strong<dyn Cb>,
    state: Arc<Mutex<SessionState>>,
    cancel: Arc<AtomicBool>,
    preview: Option<camera::PreviewSurface>,
) {
    let secure = unlock::is_secure_camera();
    let mut camera = match camera::Camera::open_with_preview(secure, preview) {
        Ok(camera) => camera,
        Err(code) => {
            logw!("enroll camera open failed: {code}");
            notify_error(&callback, Error::UNABLE_TO_PROCESS, 0);
            restore_shared(&state);
            return;
        }
    };
    let (frame_tx, frame_rx) = std::sync::mpsc::sync_channel::<Vec<u8>>(1);
    let (res_tx, res_rx) = std::sync::mpsc::channel::<(u32, u32)>();
    let worker_busy = Arc::new(AtomicBool::new(false));
    let worker_busy_bg = Arc::clone(&worker_busy);
    let worker_handle = thread::Builder::new()
        .name("face-enroll-st".into())
        .spawn(move || {
            while let Ok(mut nv12) = frame_rx.recv() {
                let res = unlock::process_frame_with_no_secure(&mut nv12);
                worker_busy_bg.store(false, Ordering::Release);
                if res_tx.send(res).is_err() {
                    break;
                }
            }
        })
        .ok();

    let deadline = Instant::now() + ENROLL_TIMEOUT;
    let mut timed_out = false;
    let mut first_frame_at: Option<Instant> = None;
    let mut progress_remaining = 5i32;
    let mut last_raw: Option<u32> = None;
    while !cancel.load(Ordering::SeqCst) && camera::camera_error() == 0 {
        if !camera::wait_frame(deadline) {
            timed_out = true;
            break;
        }
        if cancel.load(Ordering::SeqCst) {
            break;
        }
        // Always drain ImageReader immediately so Camera2 never stalls the live preview.
        while let Some(image) = camera.acquire_latest() {
            if !worker_busy.load(Ordering::Acquire) {
                if let Some(nv12) = camera.copy_nv12_and_release(image) {
                    worker_busy.store(true, Ordering::Release);
                    if frame_tx.try_send(nv12).is_err() {
                        worker_busy.store(false, Ordering::Release);
                    }
                }
            } else {
                camera.delete_image(image);
            }
        }
        let mut finished = false;
        while let Ok((status, info)) = res_rx.try_recv() {
            if status == unlock::FRAME_PROCESSING {
                let now = Instant::now();
                if first_frame_at.is_none() {
                    first_frame_at = Some(now);
                    notify_enroll_progress(&callback, 0, 5);
                    progress_remaining = 4;
                    notify_enroll_progress(&callback, 0, progress_remaining);
                } else if progress_remaining > 1 {
                    let elapsed = now.duration_since(first_frame_at.unwrap());
                    let due = Duration::from_millis(350 * (5 - progress_remaining) as u64);
                    if elapsed >= due {
                        progress_remaining -= 1;
                        notify_enroll_progress(&callback, 0, progress_remaining);
                    }
                }
                if last_raw != Some(info) {
                    logi!(
                        "enroll info={info} -> help={}",
                        oplus_help_code(info)
                    );
                    last_raw = Some(info);
                }
                let frame = enrollment_frame(info);
                if let Err(e) = callback.r#onEnrollmentFrame(&frame) {
                    logw!("onEnrollmentFrame callback failed: {e:?}");
                }
            } else if status == unlock::FRAME_FINISHED {
                finished = true;
                break;
            }
        }
        if finished {
            // SenseTime GPU enroll completes in 1-2 frames; keep camera preview
            // streaming smoothly while stepping remaining progress 4->3->2->1
            // so ColorOS FaceEnrollNewActivity renders a smooth live preview.
            let mut rem = progress_remaining.min(4);
            while rem >= 1 && !cancel.load(Ordering::SeqCst) && camera::camera_error() == 0 {
                notify_enroll_progress(&callback, 0, rem);
                let step_deadline = Instant::now() + Duration::from_millis(320);
                while Instant::now() < step_deadline
                    && !cancel.load(Ordering::SeqCst)
                    && camera::camera_error() == 0
                {
                    if !camera::wait_frame(step_deadline) {
                        break;
                    }
                    while let Some(img) = camera.acquire_latest() {
                        camera.delete_image(img);
                    }
                }
                rem -= 1;
            }
            break;
        }
    }
    drop(frame_tx);
    if let Some(h) = worker_handle {
        let _ = h.join();
    }
    let enrollment_id = unlock::enroll_end();
    let camera_error = camera::camera_error();
    let success = camera_error == 0
        && !timed_out
        && !cancel.load(Ordering::SeqCst)
        && enrollment_id != unlock::AUTHENTICATE_END_FAIL as i32;
    if success {
        // Reset HAL state BEFORE reporting enroll completion so follow-up
        // revokeChallenge / InvalidationRequester / authenticate never hit state errors,
        // while keeping the preview camera live in a cancellable background thread
        // during ColorOS FaceEnrollNewActivity's ~2s completion animation.
        restore_shared(&state);
        notify_enroll_progress(&callback, enrollment_id, 0);
        start_preview_hold(camera);
        return;
    }
    if camera_error != 0 {
        notify_error(&callback, Error::HW_UNAVAILABLE, 0);
    } else if timed_out {
        notify_error(&callback, Error::TIMEOUT, 0);
    } else if cancel.load(Ordering::SeqCst) {
        notify_error(&callback, Error::CANCELED, 0);
    } else {
        notify_error(&callback, Error::UNABLE_TO_PROCESS, 0);
    }
    restore_shared(&state);
    if camera_error == 0 {
        // Keep the preview alive on failure or cancel; retry reuses this camera.
        camera.park();
    } else {
        drop(camera);
    }
}

fn run_authenticate(
    callback: Strong<dyn Cb>,
    state: Arc<Mutex<SessionState>>,
    cancel: Arc<AtomicBool>,
) {
    let secure = unlock::is_secure_camera();
    let mut camera = match camera::Camera::open(secure) {
        Ok(camera) => camera,
        Err(code) => {
            if code == 2 {
                notify_error(&callback, Error::VENDOR, VENDOR_CAMERA_ERROR);
            } else {
                notify_error(&callback, Error::UNABLE_TO_PROCESS, 0);
            }
            restore_shared(&state);
            return;
        }
    };
    let deadline = Instant::now() + AUTHENTICATE_TIMEOUT;
    let mut timed_out = false;
    let mut last_hint: Option<u32> = None;
    let mut last_hint_at = Instant::now() - Duration::from_secs(1);
    while !cancel.load(Ordering::SeqCst) && camera::camera_error() == 0 {
        if !camera::wait_frame(deadline) {
            timed_out = true;
            break;
        }
        if cancel.load(Ordering::SeqCst) {
            break;
        }
        let Some(image) = camera.acquire_latest() else {
            continue;
        };
        let result = unsafe { camera.process(image) };
        camera.delete_image(image);
        if let Some((status, info)) = result {
            if status == unlock::FRAME_PROCESSING {
                let now = Instant::now();
                if last_hint != Some(info) || now.duration_since(last_hint_at) >= Duration::from_millis(200) {
                    last_hint = Some(info);
                    last_hint_at = now;
                    let frame = authentication_frame(info);
                    if let Err(e) = callback.r#onAuthenticationFrame(&frame) {
                        logw!("onAuthenticationFrame callback failed: {e:?}");
                    }
                }
            } else if status == unlock::FRAME_FINISHED {
                break;
            }
        }
    }
    let (end_code, enrollment_id, token) = unlock::authenticate_end();
    let camera_error = camera::camera_error();
    // Notify the framework BEFORE closing the Camera2 session so lockscreen
    // unlocks immediately instead of blocking 400-800ms on ACameraDevice_close.
    if camera_error != 0 {
        notify_error(&callback, Error::HW_UNAVAILABLE, 0);
    } else if cancel.load(Ordering::SeqCst) {
        notify_error(&callback, Error::CANCELED, 0);
    } else if timed_out {
        notify_error(&callback, Error::TIMEOUT, 0);
    } else if end_code != unlock::AUTHENTICATE_END_OK {
        if let Err(e) = callback.r#onAuthenticationFailed() {
            logw!("onAuthenticationFailed callback failed: {e:?}");
        }
    } else if let Some(token) = token {
        if let Err(e) = callback.r#onAuthenticationSucceeded(enrollment_id, &token) {
            logw!("onAuthenticationSucceeded callback failed: {e:?}");
        }
    } else if let Err(e) = callback.r#onAuthenticationFailed() {
        logw!("onAuthenticationFailed callback failed: {e:?}");
    }
    drop(camera);
    restore_shared(&state);
}

impl Interface for Session {}

impl SessionTrait for Session {
    fn r#generateChallenge(&self) -> binder::Result<()> {
        logi!("Try generateChallenge");
        if !self.begin("generateChallenge") {
            let _ = self.callback.r#onChallengeGenerated(0);
            return Ok(());
        }
        let challenge = if unlock::ready() {
            unlock::generate_challenge().unwrap_or(0)
        } else {
            0
        };
        logi!("generateChallenge -> {challenge}");
        if let Err(e) = self.callback.r#onChallengeGenerated(challenge) {
            logw!("onChallengeGenerated callback failed: {e:?}");
        }
        self.restore();
        Ok(())
    }

    fn r#revokeChallenge(&self, challenge: i64) -> binder::Result<()> {
        logi!("Try revokeChallenge {challenge}");
        if !self.begin("revokeChallenge") {
            let _ = self.callback.r#onChallengeRevoked(0);
            return Ok(());
        }
        let revoked = if unlock::ready() {
            unlock::revoke_challenge(challenge)
        } else {
            0
        };
        if let Err(e) = self.callback.r#onChallengeRevoked(revoked) {
            logw!("onChallengeRevoked callback failed: {e:?}");
        }
        self.restore();
        Ok(())
    }

    fn r#getEnrollmentConfig(
        &self,
        _enrollment_type: EnrollmentType,
    ) -> binder::Result<Vec<EnrollmentStageConfig>> {
        Ok(Vec::new())
    }

    fn r#enroll(
        &self,
        hat: &HardwareAuthToken,
        enrollment_type: EnrollmentType,
        features: &[Feature],
        preview_surface: Option<&NativeHandle>,
    ) -> binder::Result<Strong<dyn CancellationTrait>> {
        logi!("Try enroll");
        stop_preview_hold();
        let cancel = Arc::new(AtomicBool::new(false));
        if !self.begin("enroll") {
            self.on_error(Error::VENDOR, VENDOR_STATE_MACHINE_ERROR);
            return Ok(self.signal(cancel));
        }
        let status = unlock::enroll_start(hat, enrollment_type, features);
        if status != unlock::ENROLL_START_OK {
            logw!("Enroll start fail! return: {status}");
            self.on_error(Error::UNABLE_TO_PROCESS, 0);
            self.restore();
            return Ok(self.signal(cancel));
        }
        let preview = match preview_surface {
            Some(handle) => match camera::PreviewSurface::from_native_handle(handle) {
                Some(preview) => Some(preview),
                None => {
                    logw!("Invalid preview surface, enrolling without preview");
                    None
                }
            },
            None => None,
        };
        let callback = self.callback.clone();
        let state = self.state.clone();
        let worker_cancel = cancel.clone();
        if let Err(e) = thread::Builder::new()
            .name("face-enroll".into())
            .spawn(move || run_enroll(callback, state, worker_cancel, preview))
        {
            logw!("Create enroll thread fail! err: {e:?}");
            self.restore();
            self.on_error(Error::UNABLE_TO_PROCESS, 0);
        }
        Ok(self.signal(cancel))
    }

    fn r#authenticate(
        &self,
        operation_id: i64,
    ) -> binder::Result<Strong<dyn CancellationTrait>> {
        logi!("authenticate operation={operation_id}");
        stop_preview_hold();
        let cancel = Arc::new(AtomicBool::new(false));
        if !self.begin("authenticate") {
            self.on_error(Error::VENDOR, VENDOR_STATE_MACHINE_ERROR);
            return Ok(self.signal(cancel));
        }
        let (status, value) = unlock::authenticate_start();
        if status == unlock::AUTHENTICATE_SUCCESS {
            if let Err(e) = self.callback.r#onLockoutTimed(value as i64) {
                logw!("onLockoutTimed callback failed: {e:?}");
            }
            self.restore();
            return Ok(self.signal(cancel));
        }
        if status == unlock::AUTHENTICATE_RETRY {
            if let Err(e) = self.callback.r#onLockoutPermanent() {
                logw!("onLockoutPermanent callback failed: {e:?}");
            }
            self.restore();
            return Ok(self.signal(cancel));
        }
        if status != unlock::AUTHENTICATE_CONTINUE {
            logw!("Auth start fail! Error code: {status}");
            self.on_error(Error::UNABLE_TO_PROCESS, 0);
            self.restore();
            return Ok(self.signal(cancel));
        }
        let callback = self.callback.clone();
        let state = self.state.clone();
        let worker_cancel = cancel.clone();
        if let Err(e) = thread::Builder::new()
            .name("face-authenticate".into())
            .spawn(move || run_authenticate(callback, state, worker_cancel))
        {
            logw!("Create authenticate thread fail! err: {e:?}");
            self.restore();
            self.on_error(Error::UNABLE_TO_PROCESS, 0);
        }
        Ok(self.signal(cancel))
    }

    fn r#detectInteraction(&self) -> binder::Result<Strong<dyn CancellationTrait>> {
        logw!("detectInteraction is not supported");
        self.on_error(Error::UNABLE_TO_PROCESS, 0);
        Ok(self.signal(Arc::new(AtomicBool::new(false))))
    }

    fn r#enumerateEnrollments(&self) -> binder::Result<()> {
        logi!("Try enumerateEnrollments");
        if !self.begin("enumerateEnrollments") {
            self.on_error(Error::VENDOR, VENDOR_STATE_MACHINE_ERROR);
            return Ok(());
        }
        if !unlock::ready() {
            self.on_error(Error::UNABLE_TO_PROCESS, 0);
        } else {
            let ids = unlock::enumerate_enrollments();
            if let Err(e) = self.callback.r#onEnrollmentsEnumerated(&ids) {
                logw!("onEnrollmentsEnumerated callback failed: {e:?}");
            }
        }
        self.restore();
        Ok(())
    }

    fn r#removeEnrollments(&self, enrollment_ids: &[i32]) -> binder::Result<()> {
        logi!("Try removeEnrollments {enrollment_ids:?}");
        if !self.begin("removeEnrollments") {
            self.on_error(Error::VENDOR, VENDOR_STATE_MACHINE_ERROR);
            return Ok(());
        }
        if !unlock::ready() || !unlock::remove_enrollments(enrollment_ids) {
            self.on_error(Error::UNABLE_TO_PROCESS, 0);
        } else if let Err(e) = self.callback.r#onEnrollmentsRemoved(enrollment_ids) {
            logw!("onEnrollmentsRemoved callback failed: {e:?}");
        }
        self.restore();
        Ok(())
    }

    fn r#getFeatures(&self) -> binder::Result<()> {
        logi!("Try getFeatures");
        if !self.begin("getFeatures") {
            self.on_error(Error::VENDOR, VENDOR_STATE_MACHINE_ERROR);
            return Ok(());
        }
        if !unlock::ready() || unlock::enrolled_faces() == 0 {
            self.on_error(Error::UNABLE_TO_PROCESS, 0);
        } else {
            let features = unlock::get_features();
            if let Err(e) = self.callback.r#onFeaturesRetrieved(&features) {
                logw!("onFeaturesRetrieved callback failed: {e:?}");
            }
        }
        self.restore();
        Ok(())
    }

    fn r#setFeature(
        &self,
        hat: &HardwareAuthToken,
        feature: Feature,
        enabled: bool,
    ) -> binder::Result<()> {
        logi!("Try setFeature enabled={enabled}");
        if !self.begin("setFeature") {
            self.on_error(Error::VENDOR, VENDOR_STATE_MACHINE_ERROR);
            return Ok(());
        }
        if !unlock::ready()
            || unlock::enrolled_faces() == 0
            || !unlock::set_feature(hat, feature, enabled)
        {
            self.on_error(Error::UNABLE_TO_PROCESS, 0);
        } else if let Err(e) = self.callback.r#onFeatureSet(feature) {
            logw!("onFeatureSet callback failed: {e:?}");
        }
        self.restore();
        Ok(())
    }

    fn r#getAuthenticatorId(&self) -> binder::Result<()> {
        logi!("Try getAuthenticatorId");
        if !self.begin("getAuthenticatorId") {
            let _ = self.callback.r#onAuthenticatorIdRetrieved(0);
            return Ok(());
        }
        let id = if unlock::ready() {
            unlock::authenticator_id()
        } else {
            0
        };
        if let Err(e) = self.callback.r#onAuthenticatorIdRetrieved(id) {
            logw!("onAuthenticatorIdRetrieved callback failed: {e:?}");
        }
        self.restore();
        Ok(())
    }

    fn r#invalidateAuthenticatorId(&self) -> binder::Result<()> {
        logi!("Try invalidateAuthenticatorId");
        if !self.begin("invalidateAuthenticatorId") {
            let _ = self.callback.r#onAuthenticatorIdInvalidated(0);
            return Ok(());
        }
        let id = if unlock::ready() {
            unlock::invalidate_authenticator_id()
        } else {
            0
        };
        if let Err(e) = self.callback.r#onAuthenticatorIdInvalidated(id) {
            logw!("onAuthenticatorIdInvalidated callback failed: {e:?}");
        }
        self.restore();
        Ok(())
    }

    fn r#resetLockout(&self, hat: &HardwareAuthToken) -> binder::Result<()> {
        logi!("Try resetLockout");
        if !self.begin("resetLockout") {
            self.on_error(Error::VENDOR, VENDOR_STATE_MACHINE_ERROR);
            return Ok(());
        }
        if !unlock::ready() || !unlock::reset_lockout(hat) {
            self.on_error(Error::UNABLE_TO_PROCESS, 0);
        } else if let Err(e) = self.callback.r#onLockoutCleared() {
            logw!("onLockoutCleared callback failed: {e:?}");
        }
        self.restore();
        Ok(())
    }

    fn r#close(&self) -> binder::Result<()> {
        stop_preview_hold();
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        *state = SessionState::Closed;
        drop(state);
        if let Err(e) = self.callback.r#onSessionClosed() {
            logw!("onSessionClosed callback failed: {e:?}");
        }
        Ok(())
    }

    fn r#authenticateWithContext(
        &self,
        operation_id: i64,
        _context: &OperationContext,
    ) -> binder::Result<Strong<dyn CancellationTrait>> {
        self.r#authenticate(operation_id)
    }

    fn r#enrollWithContext(
        &self,
        hat: &HardwareAuthToken,
        enrollment_type: EnrollmentType,
        features: &[Feature],
        preview_surface: Option<&NativeHandle>,
        _context: &OperationContext,
    ) -> binder::Result<Strong<dyn CancellationTrait>> {
        self.r#enroll(hat, enrollment_type, features, preview_surface)
    }

    fn r#detectInteractionWithContext(
        &self,
        _context: &OperationContext,
    ) -> binder::Result<Strong<dyn CancellationTrait>> {
        self.r#detectInteraction()
    }

    fn r#onContextChanged(&self, _context: &OperationContext) -> binder::Result<()> {
        Ok(())
    }
}

struct CancellationSignal {
    cancel: Arc<AtomicBool>,
}

impl Interface for CancellationSignal {}

impl CancellationTrait for CancellationSignal {
    fn r#cancel(&self) -> binder::Result<()> {
        logi!("Session cancel");
        self.cancel.store(true, Ordering::SeqCst);
        camera::wake();
        Ok(())
    }
}

