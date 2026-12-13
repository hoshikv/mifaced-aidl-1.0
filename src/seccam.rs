use crate::mangled::_6_vendor_6_xiaomi_8_hardware_6_seccam_17_IMiSecCamCallback as CallbackTrait;
use crate::mangled::_6_vendor_6_xiaomi_8_hardware_6_seccam_9_IMiSecCam as MiSecCamTrait;
use crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle as NativeHandle;
use crate::{logi, logw};
use binder::{Interface, Strong};
use std::sync::Mutex;

const VERSION: i32 = 300;
const ERR_BUSY: i32 = -3;
const ERR_INVALID_HANDLE: i32 = -4;
const ERR_TA_UNAVAILABLE: i32 = -14;

pub struct MiSecCam {
    callback: Mutex<Option<Strong<dyn CallbackTrait>>>,
}

impl MiSecCam {
    pub fn new() -> Self {
        Self {
            callback: Mutex::new(None),
        }
    }
}

impl Interface for MiSecCam {}

impl MiSecCamTrait for MiSecCam {
    fn r#getVersion(&self, _version_type: i32) -> binder::Result<i32> {
        logi!("getVersion");
        Ok(VERSION)
    }

    fn r#initSecCam(&self, handle: &mut NativeHandle) -> binder::Result<i32> {
        logi!("initSecCam with {} fd(s)", handle.fds.len());
        if handle.fds.is_empty() {
            logw!("NativeHandle is nullptr");
            return Ok(ERR_INVALID_HANDLE);
        }
        logw!("initSecCam: seccammi/TA implementation is not available");
        Ok(ERR_TA_UNAVAILABLE)
    }

    fn r#openSecCam(
        &self,
        camera_id: i32,
        callback: &Strong<dyn CallbackTrait>,
    ) -> binder::Result<i32> {
        logi!("openSecCam cameraID={camera_id}");
        *self.callback.lock().unwrap_or_else(|e| e.into_inner()) = Some(callback.clone());
        Ok(ERR_BUSY)
    }

    fn r#getSecImg(&self, _index: i32, image: &mut NativeHandle) -> binder::Result<i32> {
        logi!("getSecImg with {} fd(s)", image.fds.len());
        if image.fds.is_empty() {
            return Ok(ERR_INVALID_HANDLE);
        }
        logw!("getSecImg: seccammi/faceutils TA implementation is not available");
        Ok(ERR_TA_UNAVAILABLE)
    }

    fn r#closeSecCam(&self) -> binder::Result<i32> {
        logi!("closeSecCam");
        self.callback
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        Ok(0)
    }
}
