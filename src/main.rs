use binder::BinderFeatures;
use mifaced::IFace::BnFace;
use mifaced::IMiSecCam::BnMiSecCam;
use mifaced::seccam::MiSecCam;
use mifaced::service::Face;
use mifaced::{loge, logi, logw};

const FACE_SERVICE: &str = "android.hardware.biometrics.face.IFace/default";
const SECCAM_SERVICE: &str = "vendor.xiaomi.hardware.seccam.IMiSecCam/default";

fn main() {
    logi!("Mi face service is starting...");

    if std::path::Path::new("/data/local/tmp/camtest").exists() {
        logi!("camtest start");
        match mifaced::camera::Camera::open(true) {
            Ok(_camera) => {
                logi!("camtest opened");
                std::thread::sleep(std::time::Duration::from_millis(1000));
            }
            Err(code) => logw!("camtest failed: {code}"),
        }
        logi!("camtest end");
    }

    binder::ProcessState::set_thread_pool_max_thread_count(0);

    let face = Face::new();
    face.init();

    let face_binder = BnFace::new_binder(face, BinderFeatures::default());
    match binder::add_service(FACE_SERVICE, face_binder.as_binder()) {
        Ok(()) => logi!("IFace registered"),
        Err(e) => loge!("failed to register {FACE_SERVICE}: {e:?}"),
    }

    let seccam_binder = BnMiSecCam::new_binder(MiSecCam::new(), BinderFeatures::default());
    match binder::add_service(SECCAM_SERVICE, seccam_binder.as_binder()) {
        Ok(()) => logi!("IMiSecCam registered"),
        Err(e) => loge!("failed to register {SECCAM_SERVICE}: {e:?}"),
    }

    logi!("Mi face service started!");
    binder::ProcessState::join_thread_pool();
}
