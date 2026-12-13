#![allow(non_snake_case)]

use binder::{BinderFeatures, Interface, Strong};
use mifaced::ISessionCallback::BnSessionCallback;
use mifaced::mangled::_7_android_8_hardware_9_keymaster_17_HardwareAuthToken as HardwareAuthToken;
use mifaced::mangled::_7_android_8_hardware_10_biometrics_4_face_5_Error as Error;
use mifaced::mangled::_7_android_8_hardware_10_biometrics_4_face_5_IFace as IFaceTrait;
use mifaced::mangled::_7_android_8_hardware_10_biometrics_4_face_7_Feature as Feature;
use mifaced::mangled::_7_android_8_hardware_10_biometrics_4_face_15_EnrollmentFrame as EnrollmentFrame;
use mifaced::mangled::_7_android_8_hardware_10_biometrics_4_face_16_ISessionCallback as Cb;
use mifaced::mangled::_7_android_8_hardware_10_biometrics_4_face_19_AuthenticationFrame as AuthenticationFrame;
use mifaced::{loge, logi};
use std::time::Duration;

const FACE_SERVICE: &str = "android.hardware.biometrics.face.IFace/default";

struct ClientCallback;

impl Interface for ClientCallback {}

impl Cb for ClientCallback {
    fn r#onChallengeGenerated(&self, challenge: i64) -> binder::Result<()> {
        logi!("callback onChallengeGenerated challenge={challenge}");
        Ok(())
    }

    fn r#onChallengeRevoked(&self, challenge: i64) -> binder::Result<()> {
        logi!("callback onChallengeRevoked challenge={challenge}");
        Ok(())
    }

    fn r#onAuthenticationFrame(&self, frame: &AuthenticationFrame) -> binder::Result<()> {
        logi!(
            "callback onAuthenticationFrame acquired={} vendor={}",
            frame.data.acquiredInfo.0,
            frame.data.vendorCode
        );
        Ok(())
    }

    fn r#onEnrollmentFrame(&self, frame: &EnrollmentFrame) -> binder::Result<()> {
        logi!(
            "callback onEnrollmentFrame stage={} acquired={} vendor={}",
            frame.stage.0,
            frame.data.acquiredInfo.0,
            frame.data.vendorCode
        );
        Ok(())
    }

    fn r#onError(&self, error: Error, vendorCode: i32) -> binder::Result<()> {
        logi!("callback onError error={} vendor={vendorCode}", error.0);
        Ok(())
    }

    fn r#onEnrollmentProgress(&self, enrollmentId: i32, remaining: i32) -> binder::Result<()> {
        logi!("callback onEnrollmentProgress id={enrollmentId} remaining={remaining}");
        Ok(())
    }

    fn r#onAuthenticationSucceeded(
        &self,
        enrollmentId: i32,
        hat: &HardwareAuthToken,
    ) -> binder::Result<()> {
        logi!(
            "callback onAuthenticationSucceeded id={enrollmentId} mac_len={}",
            hat.mac.len()
        );
        Ok(())
    }

    fn r#onAuthenticationFailed(&self) -> binder::Result<()> {
        logi!("callback onAuthenticationFailed");
        Ok(())
    }

    fn r#onLockoutTimed(&self, durationMillis: i64) -> binder::Result<()> {
        logi!("callback onLockoutTimed duration={durationMillis}");
        Ok(())
    }

    fn r#onLockoutPermanent(&self) -> binder::Result<()> {
        logi!("callback onLockoutPermanent");
        Ok(())
    }

    fn r#onLockoutCleared(&self) -> binder::Result<()> {
        logi!("callback onLockoutCleared");
        Ok(())
    }

    fn r#onInteractionDetected(&self) -> binder::Result<()> {
        logi!("callback onInteractionDetected");
        Ok(())
    }

    fn r#onEnrollmentsEnumerated(&self, enrollmentIds: &[i32]) -> binder::Result<()> {
        logi!("callback onEnrollmentsEnumerated ids={enrollmentIds:?}");
        Ok(())
    }

    fn r#onFeaturesRetrieved(&self, features: &[Feature]) -> binder::Result<()> {
        logi!(
            "callback onFeaturesRetrieved features={:?}",
            features.iter().map(|feature| feature.0).collect::<Vec<_>>()
        );
        Ok(())
    }

    fn r#onFeatureSet(&self, feature: Feature) -> binder::Result<()> {
        logi!("callback onFeatureSet feature={}", feature.0);
        Ok(())
    }

    fn r#onEnrollmentsRemoved(&self, enrollmentIds: &[i32]) -> binder::Result<()> {
        logi!("callback onEnrollmentsRemoved ids={enrollmentIds:?}");
        Ok(())
    }

    fn r#onAuthenticatorIdRetrieved(&self, authenticatorId: i64) -> binder::Result<()> {
        logi!("callback onAuthenticatorIdRetrieved id={authenticatorId}");
        Ok(())
    }

    fn r#onAuthenticatorIdInvalidated(&self, newAuthenticatorId: i64) -> binder::Result<()> {
        logi!("callback onAuthenticatorIdInvalidated id={newAuthenticatorId}");
        Ok(())
    }

    fn r#onSessionClosed(&self) -> binder::Result<()> {
        logi!("callback onSessionClosed");
        Ok(())
    }
}

fn main() {
    logi!("test_client start");

    let face: Strong<dyn IFaceTrait> = match binder::get_interface(FACE_SERVICE) {
        Ok(face) => face,
        Err(e) => {
            loge!("get {FACE_SERVICE} failed: {e:?}");
            return;
        }
    };

    match face.r#getSensorProps() {
        Ok(props) => {
            for props in &props {
                logi!(
                    "sensor id={} strength={} max_enrollments={} preview={}x{}",
                    props.commonProps.sensorId,
                    props.commonProps.sensorStrength.0,
                    props.commonProps.maxEnrollmentsPerUser,
                    props.enrollPreviewWidth,
                    props.enrollPreviewHeight
                );
            }
        }
        Err(e) => loge!("getSensorProps failed: {e:?}"),
    }

    let callback = BnSessionCallback::new_binder(ClientCallback, BinderFeatures::default());
    match face.r#createSession(8, 0, &callback) {
        Ok(session) => {
            logi!("createSession ok");
            if let Err(e) = session.r#enumerateEnrollments() {
                loge!("enumerateEnrollments failed: {e:?}");
            }
            std::thread::sleep(Duration::from_millis(500));
            if let Err(e) = session.r#close() {
                loge!("close failed: {e:?}");
            }
        }
        Err(e) => loge!("createSession failed: {e:?}"),
    }

    logi!("test_client end");
}
