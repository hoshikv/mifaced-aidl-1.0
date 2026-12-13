use crate::logi;
use crate::logw;
use crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle as NativeHandle;
use std::ffi::{CStr, CString};
use std::os::fd::AsRawFd;
use std::os::raw::{c_char, c_int, c_void};
use std::ptr;
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

const CAMERA_OK: i32 = 0;
const CAMERA_DISCONNECTED: i32 = -0x271a;
const TEMPLATE_PREVIEW: u32 = 1;
const CONTROL_AE_EXPOSURE_COMPENSATION: u32 = 0x10001;
const CONTROL_AE_TARGET_FPS_RANGE: u32 = 0x10005;
const LENS_FACING: u32 = 0x80005;
const LENS_FACING_FRONT: i32 = 0;
const IMAGE_FORMAT_YUV_420_888: i32 = 0x23;
const USAGE_CPU_READ_OFTEN: u64 = 3;
const USAGE_PROTECTED: u64 = 0x4000;
const IMAGE_WIDTH: i32 = 640;
const IMAGE_HEIGHT: i32 = 480;
const MAX_IMAGES: i32 = 8;

type Status = i32;

type ManagerCreate = unsafe extern "C" fn() -> *mut c_void;
type ManagerDelete = unsafe extern "C" fn(*mut c_void);
type GetCameraIdList =
    unsafe extern "C" fn(*mut c_void, *mut *mut CameraIdList) -> Status;
type DeleteCameraIdList = unsafe extern "C" fn(*mut CameraIdList);
type GetCharacteristics =
    unsafe extern "C" fn(*mut c_void, *const c_char, *mut *mut c_void) -> Status;
type GetConstEntry =
    unsafe extern "C" fn(*mut c_void, u32, *mut MetadataEntry) -> Status;
type MetadataFree = unsafe extern "C" fn(*mut c_void);
type OpenCamera = unsafe extern "C" fn(
    *mut c_void,
    *const c_char,
    *const DeviceCallbacks,
    *mut *mut c_void,
) -> Status;
type GetTagFromName =
    unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char, *mut u32) -> Status;
type DeviceClose = unsafe extern "C" fn(*mut c_void) -> Status;
type CreateCaptureRequest =
    unsafe extern "C" fn(*mut c_void, u32, *mut *mut c_void) -> Status;
type SetEntryI32 =
    unsafe extern "C" fn(*mut c_void, u32, u32, *const i32) -> Status;
type CreateSessionWithParams = unsafe extern "C" fn(
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *const SessionCallbacks,
    *mut *mut c_void,
) -> Status;
type SetRepeatingRequest = unsafe extern "C" fn(
    *mut c_void,
    *const c_void,
    c_int,
    *mut *mut c_void,
    *mut c_int,
) -> Status;
type StopRepeating = unsafe extern "C" fn(*mut c_void) -> Status;
type SessionClose = unsafe extern "C" fn(*mut c_void);
type ContainerCreate = unsafe extern "C" fn(*mut *mut c_void) -> Status;
type ContainerAdd = unsafe extern "C" fn(*mut c_void, *mut c_void) -> Status;
type ContainerFree = unsafe extern "C" fn(*mut c_void);
type OutputCreate = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> Status;
type OutputFree = unsafe extern "C" fn(*mut c_void);
type TargetCreate = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> Status;
type TargetFree = unsafe extern "C" fn(*mut c_void);
type RequestAddTarget = unsafe extern "C" fn(*mut c_void, *mut c_void) -> Status;
type RequestFree = unsafe extern "C" fn(*mut c_void);
type ReaderNew = unsafe extern "C" fn(
    i32,
    i32,
    i32,
    u64,
    i32,
    *mut *mut c_void,
) -> Status;
type ReaderListener = unsafe extern "C" fn(*mut c_void, *const ImageListener) -> Status;
type ReaderWindow = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> Status;
type ReaderAcquire = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> Status;
type ReaderDelete = unsafe extern "C" fn(*mut c_void);
type ImageDelete = unsafe extern "C" fn(*mut c_void);
type ImageGetFormat = unsafe extern "C" fn(*mut c_void, *mut i32) -> Status;
type ImageGetWidth = unsafe extern "C" fn(*mut c_void, *mut i32) -> Status;
type ImageGetHeight = unsafe extern "C" fn(*mut c_void, *mut i32) -> Status;
type ImageGetPlaneCount = unsafe extern "C" fn(*mut c_void, *mut i32) -> Status;
type ImageGetPixelStride = unsafe extern "C" fn(*mut c_void, i32, *mut i32) -> Status;
type ImageGetRowStride = unsafe extern "C" fn(*mut c_void, i32, *mut i32) -> Status;
type ImageGetPlaneData =
    unsafe extern "C" fn(*mut c_void, i32, *mut *mut u8, *mut i32) -> Status;
type ImageGetHardwareBuffer =
    unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> Status;
type HardwareBufferNativeHandle = unsafe extern "C" fn(*mut c_void) -> *mut i32;

struct Api {
    _camera_lib: *mut c_void,
    _media_lib: *mut c_void,
    _nativewindow_lib: *mut c_void,
    manager_create: ManagerCreate,
    manager_delete: ManagerDelete,
    get_camera_id_list: GetCameraIdList,
    delete_camera_id_list: DeleteCameraIdList,
    get_characteristics: GetCharacteristics,
    get_const_entry: GetConstEntry,
    metadata_free: MetadataFree,
    open_camera: OpenCamera,
    get_tag_from_name: GetTagFromName,
    device_close: DeviceClose,
    create_capture_request: CreateCaptureRequest,
    set_entry_i32: SetEntryI32,
    create_session: CreateSessionWithParams,
    set_repeating: SetRepeatingRequest,
    stop_repeating: StopRepeating,
    session_close: SessionClose,
    container_create: ContainerCreate,
    container_add: ContainerAdd,
    container_free: ContainerFree,
    output_create: OutputCreate,
    output_free: OutputFree,
    target_create: TargetCreate,
    target_free: TargetFree,
    request_add_target: RequestAddTarget,
    request_free: RequestFree,
    reader_new: ReaderNew,
    reader_listener: ReaderListener,
    reader_window: ReaderWindow,
    reader_acquire: ReaderAcquire,
    reader_delete: ReaderDelete,
    image_delete: ImageDelete,
    image_get_format: ImageGetFormat,
    image_get_width: ImageGetWidth,
    image_get_height: ImageGetHeight,
    image_get_plane_count: ImageGetPlaneCount,
    image_get_pixel_stride: ImageGetPixelStride,
    image_get_row_stride: ImageGetRowStride,
    image_get_plane_data: ImageGetPlaneData,
    image_get_hardware_buffer: ImageGetHardwareBuffer,
    hardware_buffer_native_handle: HardwareBufferNativeHandle,
}

unsafe impl Send for Api {}
unsafe impl Sync for Api {}

#[repr(C)]
struct CameraIdList {
    num_cameras: i32,
    camera_ids: *mut *const c_char,
}

#[repr(C)]
struct MetadataEntry {
    tag: u32,
    type_: u32,
    count: u32,
    padding: u32,
    data: *const c_void,
}

#[repr(C)]
#[derive(Default)]
struct DeviceCallbacks {
    context: *mut c_void,
    on_disconnected: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    on_error: Option<unsafe extern "C" fn(*mut c_void, *mut c_void, c_int)>,
}

#[repr(C)]
#[derive(Default)]
struct SessionCallbacks {
    context: *mut c_void,
    on_closed: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    on_ready: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    on_active: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
}

#[repr(C)]
struct ImageListener {
    context: *mut c_void,
    on_image_available: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
}

static API: OnceLock<Option<Api>> = OnceLock::new();
static FRONT_CAMERA_ID: OnceLock<CString> = OnceLock::new();
static CAMERA_ERROR: AtomicI32 = AtomicI32::new(0);
static CAMERA_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static FRAME_GENERATION: Mutex<u64> = Mutex::new(0);
static FRAME_READY: Condvar = Condvar::new();
// Enrollment failures leave the preview surface alive in ColorOS. Closing the
// camera device at that point makes the surface lose its producer and show a
// green frame, so park the paused camera and reuse it for the next attempt.
static SPARE_CAMERA: Mutex<Option<(u64, Camera)>> = Mutex::new(None);
static SPARE_GENERATION: AtomicU64 = AtomicU64::new(0);

fn sym<T: Copy>(lib: *mut c_void, name: &CStr) -> Option<T> {
    let ptr = unsafe { libc::dlsym(lib, name.as_ptr()) };
    if ptr.is_null() {
        None
    } else {
        Some(unsafe { std::mem::transmute_copy(&ptr) })
    }
}

fn open_lib(names: &[&str]) -> *mut c_void {
    for name in names {
        if let Ok(name) = CString::new(*name) {
            let handle = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW) };
            if !handle.is_null() {
                return handle;
            }
        }
    }
    ptr::null_mut()
}

#[allow(unused_unsafe)]
fn load_api() -> Option<Api> {
    let camera_lib = open_lib(&[
        "libcamera2ndk_vendor.so",
        "/vendor/lib64/libcamera2ndk_vendor.so",
        "libcamera2ndk.so",
        "/system/lib64/libcamera2ndk.so",
    ]);
    let media_lib = open_lib(&["libmediandk.so", "/system/lib64/libmediandk.so"]);
    let nativewindow_lib = open_lib(&["libnativewindow.so", "/system/lib64/libnativewindow.so"]);
    if camera_lib.is_null() || media_lib.is_null() || nativewindow_lib.is_null() {
        logw!("load camera libraries failed");
        return None;
    }
    unsafe {
        Some(Api {
            _camera_lib: camera_lib,
            _media_lib: media_lib,
            _nativewindow_lib: nativewindow_lib,
            manager_create: sym(camera_lib, c"ACameraManager_create")?,
            manager_delete: sym(camera_lib, c"ACameraManager_delete")?,
            get_camera_id_list: sym(camera_lib, c"ACameraManager_getCameraIdList")?,
            delete_camera_id_list: sym(camera_lib, c"ACameraManager_deleteCameraIdList")?,
            get_characteristics: sym(camera_lib, c"ACameraManager_getCameraCharacteristics")?,
            get_const_entry: sym(camera_lib, c"ACameraMetadata_getConstEntry")?,
            metadata_free: sym(camera_lib, c"ACameraMetadata_free")?,
            open_camera: sym(camera_lib, c"ACameraManager_openCamera")?,
            get_tag_from_name: sym(camera_lib, c"ACameraManager_getTagFromName")?,
            device_close: sym(camera_lib, c"ACameraDevice_close")?,
            create_capture_request: sym(camera_lib, c"ACameraDevice_createCaptureRequest")?,
            set_entry_i32: sym(camera_lib, c"ACaptureRequest_setEntry_i32")?,
            create_session: sym(
                camera_lib,
                c"ACameraDevice_createCaptureSessionWithSessionParameters",
            )?,
            set_repeating: sym(camera_lib, c"ACameraCaptureSession_setRepeatingRequest")?,
            stop_repeating: sym(camera_lib, c"ACameraCaptureSession_stopRepeating")?,
            session_close: sym(camera_lib, c"ACameraCaptureSession_close")?,
            container_create: sym(camera_lib, c"ACaptureSessionOutputContainer_create")?,
            container_add: sym(camera_lib, c"ACaptureSessionOutputContainer_add")?,
            container_free: sym(camera_lib, c"ACaptureSessionOutputContainer_free")?,
            output_create: sym(camera_lib, c"ACaptureSessionOutput_create")?,
            output_free: sym(camera_lib, c"ACaptureSessionOutput_free")?,
            target_create: sym(camera_lib, c"ACameraOutputTarget_create")?,
            target_free: sym(camera_lib, c"ACameraOutputTarget_free")?,
            request_add_target: sym(camera_lib, c"ACaptureRequest_addTarget")?,
            request_free: sym(camera_lib, c"ACaptureRequest_free")?,
            reader_new: sym(media_lib, c"AImageReader_newWithUsage")?,
            reader_listener: sym(media_lib, c"AImageReader_setImageListener")?,
            reader_window: sym(media_lib, c"AImageReader_getWindowNativeHandle")?,
            reader_acquire: sym(media_lib, c"AImageReader_acquireLatestImage")?,
            reader_delete: sym(media_lib, c"AImageReader_delete")?,
            image_delete: sym(media_lib, c"AImage_delete")?,
            image_get_format: sym(media_lib, c"AImage_getFormat")?,
            image_get_width: sym(media_lib, c"AImage_getWidth")?,
            image_get_height: sym(media_lib, c"AImage_getHeight")?,
            image_get_plane_count: sym(media_lib, c"AImage_getNumberOfPlanes")?,
            image_get_pixel_stride: sym(media_lib, c"AImage_getPlanePixelStride")?,
            image_get_row_stride: sym(media_lib, c"AImage_getPlaneRowStride")?,
            image_get_plane_data: sym(media_lib, c"AImage_getPlaneData")?,
            image_get_hardware_buffer: sym(media_lib, c"AImage_getHardwareBuffer")?,
            hardware_buffer_native_handle: sym(nativewindow_lib, c"AHardwareBuffer_getNativeHandle")?,
        })
    }
}

fn api() -> Option<&'static Api> {
    API.get_or_init(load_api).as_ref()
}

unsafe extern "C" fn on_device_disconnected(_context: *mut c_void, _device: *mut c_void) {
    CAMERA_ERROR.store(CAMERA_DISCONNECTED, Ordering::SeqCst);
    wake();
}

unsafe extern "C" fn on_device_error(
    _context: *mut c_void,
    _device: *mut c_void,
    error: c_int,
) {
    CAMERA_ERROR.store(error, Ordering::SeqCst);
    wake();
}

unsafe extern "C" fn on_image_available(_context: *mut c_void, _reader: *mut c_void) {
    let mut generation = FRAME_GENERATION.lock().unwrap_or_else(|e| e.into_inner());
    *generation = generation.wrapping_add(1);
    FRAME_READY.notify_all();
}

unsafe extern "C" fn on_session_closed(_context: *mut c_void, _session: *mut c_void) {}
unsafe extern "C" fn on_session_ready(_context: *mut c_void, _session: *mut c_void) {}
unsafe extern "C" fn on_session_active(_context: *mut c_void, _session: *mut c_void) {}

pub fn wake() {
    let mut generation = FRAME_GENERATION.lock().unwrap_or_else(|e| e.into_inner());
    *generation = generation.wrapping_add(1);
    FRAME_READY.notify_all();
}

pub fn camera_error() -> i32 {
    CAMERA_ERROR.load(Ordering::SeqCst)
}

pub fn busy() -> bool {
    CAMERA_BUSY.load(Ordering::SeqCst)
}

pub fn wait_frame(deadline: Instant) -> bool {
    let mut generation = FRAME_GENERATION.lock().unwrap_or_else(|e| e.into_inner());
    let start = *generation;
    loop {
        if *generation != start {
            return true;
        }
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        let (next, _) = FRAME_READY
            .wait_timeout(generation, deadline - now)
            .unwrap_or_else(|e| e.into_inner());
        generation = next;
        if *generation != start {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
    }
}

pub struct PreviewSurface {
    words: Vec<i32>,
    fds: Vec<c_int>,
    ints: Vec<i32>,
}

impl PreviewSurface {
    pub fn from_native_handle(handle: &NativeHandle) -> Option<Self> {
        if handle.r#fds.is_empty() && handle.r#ints.is_empty() {
            return None;
        }
        let mut fds = Vec::with_capacity(handle.r#fds.len());
        for fd in &handle.r#fds {
            let duplicated = unsafe { libc::dup(fd.as_raw_fd()) };
            if duplicated < 0 {
                for fd in &fds {
                    unsafe { libc::close(*fd) };
                }
                return None;
            }
            fds.push(duplicated);
        }
        let mut words = Vec::with_capacity(3 + fds.len() + handle.r#ints.len());
        words.push(12);
        words.push(fds.len() as i32);
        words.push(handle.r#ints.len() as i32);
        words.extend_from_slice(&fds);
        words.extend_from_slice(&handle.r#ints);
        logi!(
            "preview surface fds={} ints={} head={:?}",
            fds.len(),
            handle.r#ints.len(),
            &handle.r#ints[..handle.r#ints.len().min(8)]
        );
        Some(Self {
            words,
            fds,
            ints: handle.r#ints.clone(),
        })
    }

    fn as_ptr(&self) -> *mut c_void {
        self.words.as_ptr() as *mut c_void
    }
}

impl Drop for PreviewSurface {
    fn drop(&mut self) {
        for fd in &self.fds {
            unsafe { libc::close(*fd) };
        }
    }
}

pub struct Camera {
    api: &'static Api,
    manager: *mut c_void,
    device: *mut c_void,
    session: *mut c_void,
    request: *mut c_void,
    reader: *mut c_void,
    container: *mut c_void,
    output: *mut c_void,
    target: *mut c_void,
    preview: Option<PreviewSurface>,
    preview_output: *mut c_void,
    preview_target: *mut c_void,
    secure: bool,
    closed: bool,
}

unsafe impl Send for Camera {}

impl Camera {
    pub fn open(secure: bool) -> Result<Self, i32> {
        Self::open_with_preview(secure, None)
    }

    fn take_spare(secure: bool, preview: Option<&PreviewSurface>) -> Option<Self> {
        let mut slot = SPARE_CAMERA.lock().unwrap_or_else(|e| e.into_inner());
        let (_, mut camera) = slot.take()?;
        drop(slot);
        if camera.secure != secure {
            drop(camera);
            return None;
        }
        let matches = match (preview, camera.preview.as_ref()) {
            (None, None) => true,
            (Some(new), Some(old)) => old.ints == new.ints,
            _ => false,
        };
        if !matches || !camera.resume_repeating() {
            drop(camera);
            return None;
        }
        Some(camera)
    }

    fn resume_repeating(&mut self) -> bool {
        if self.session.is_null() || self.request.is_null() {
            return false;
        }
        while let Some(image) = self.acquire_latest() {
            self.delete_image(image);
        }
        let mut request = self.request;
        unsafe {
            (self.api.set_repeating)(
                self.session,
                ptr::null(),
                1,
                &mut request,
                ptr::null_mut(),
            ) == CAMERA_OK
        }
    }

    pub fn park(mut self) {
        // Keep repeating so the protected preview surface retains a live
        // producer. Stopping the stream here is what turns it green.
        self.drain_pending();
        let generation = SPARE_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
        {
            let mut slot = SPARE_CAMERA.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((_, old)) = slot.replace((generation, self)) {
                drop(old);
            }
        }
        logi!("camera parked");
        thread::spawn(move || {
            thread::sleep(Duration::from_secs(30));
            let mut slot = SPARE_CAMERA.lock().unwrap_or_else(|e| e.into_inner());
            if slot
                .as_ref()
                .is_some_and(|(candidate, _)| *candidate == generation)
            {
                *slot = None;
            }
        });
    }

    fn drain_pending(&mut self) {
        while let Some(image) = self.acquire_latest() {
            self.delete_image(image);
        }
    }

    pub fn open_with_preview(
        secure: bool,
        mut preview: Option<PreviewSurface>,
    ) -> Result<Self, i32> {
        let Some(api) = api() else {
            logw!("camera api load failed");
            return Err(1);
        };
        if let Some(mut camera) = Self::take_spare(secure, preview.as_ref()) {
            if let Some(new_preview) = preview.take() {
                camera.preview = Some(new_preview);
            }
            CAMERA_ERROR.store(0, Ordering::SeqCst);
            wake();
            logi!(
                "camera reused secure={} preview={}",
                camera.secure,
                camera.preview.is_some()
            );
            return Ok(camera);
        }
        let deadline = Instant::now() + Duration::from_millis(4000);
        loop {
            while CAMERA_BUSY.swap(true, Ordering::SeqCst) {
                if let Some(mut camera) = Self::take_spare(secure, preview.as_ref()) {
                    if let Some(new_preview) = preview.take() {
                        camera.preview = Some(new_preview);
                    }
                    CAMERA_ERROR.store(0, Ordering::SeqCst);
                    wake();
                    logi!(
                        "camera reused secure={} preview={}",
                        camera.secure,
                        camera.preview.is_some()
                    );
                    return Ok(camera);
                }
                if Instant::now() >= deadline {
                    logw!("camera is busy");
                    return Err(1);
                }
                thread::sleep(Duration::from_millis(100));
            }
            CAMERA_ERROR.store(0, Ordering::SeqCst);
            wake();
            let mut camera = Self {
                api,
                manager: ptr::null_mut(),
                device: ptr::null_mut(),
                session: ptr::null_mut(),
                request: ptr::null_mut(),
                reader: ptr::null_mut(),
                container: ptr::null_mut(),
                output: ptr::null_mut(),
                target: ptr::null_mut(),
                preview: preview.take(),
                preview_output: ptr::null_mut(),
                preview_target: ptr::null_mut(),
                secure,
                closed: false,
            };
            match unsafe { camera.build() } {
                Ok(()) => return Ok(camera),
                Err(code) => {
                    preview = camera.preview.take();
                    drop(camera);
                    if Instant::now() >= deadline {
                        return Err(code);
                    }
                    thread::sleep(Duration::from_millis(150));
                }
            }
        }
    }

    #[allow(unsafe_op_in_unsafe_fn)]
    unsafe fn build(&mut self) -> Result<(), i32> {
        macro_rules! camera_fail {
            ($stage:expr) => {{
                logw!("camera build failed: {}", $stage);
                return Err(1);
            }};
        }
        let api = self.api;
        self.manager = (api.manager_create)();
        if self.manager.is_null() {
            camera_fail!("manager_create");
        }
        let id = if let Some(cached) = FRONT_CAMERA_ID.get() {
            cached.clone()
        } else {
            let mut list = ptr::null_mut();
            if (api.get_camera_id_list)(self.manager, &mut list) != CAMERA_OK || list.is_null() {
                camera_fail!("get_camera_id_list");
            }
            let mut front = None;
            for index in 0..(*list).num_cameras.max(0) as usize {
                let id = *(*list).camera_ids.add(index);
                if id.is_null() {
                    continue;
                }
                let mut metadata = ptr::null_mut();
                if (api.get_characteristics)(self.manager, id, &mut metadata) != CAMERA_OK {
                    continue;
                }
                if !metadata.is_null() {
                    let mut entry: MetadataEntry = std::mem::zeroed();
                    if (api.get_const_entry)(metadata, LENS_FACING, &mut entry) == CAMERA_OK
                        && entry.count > 0
                        && !entry.data.is_null()
                        && *(entry.data as *const i32) == LENS_FACING_FRONT
                    {
                        front = Some(CStr::from_ptr(id).to_owned());
                    }
                    (api.metadata_free)(metadata);
                }
                if front.is_some() {
                    break;
                }
            }
            (api.delete_camera_id_list)(list);
            let Some(found) = front else {
                camera_fail!("front camera not found");
            };
            let _ = FRONT_CAMERA_ID.set(found.clone());
            found
        };

        let callbacks = DeviceCallbacks {
            context: ptr::null_mut(),
            on_disconnected: Some(on_device_disconnected),
            on_error: Some(on_device_error),
        };
        let mut device = ptr::null_mut();
        let status = (api.open_camera)(self.manager, id.as_ptr(), &callbacks, &mut device);
        if status != CAMERA_OK || device.is_null() {
            logw!("camera build failed: open_camera status={status}");
            return Err(if status == CAMERA_DISCONNECTED { 2 } else { 1 });
        }
        self.device = device;

        if (api.container_create)(&mut self.container) != CAMERA_OK || self.container.is_null() {
            camera_fail!("container_create");
        }
        if (api.create_capture_request)(self.device, TEMPLATE_PREVIEW, &mut self.request)
            != CAMERA_OK
            || self.request.is_null()
        {
            camera_fail!("create_capture_request");
        }

        let mut tag = 0u32;
        if (api.get_tag_from_name)(
            self.manager,
            id.as_ptr(),
            c"com.xiaomi.sessionparams.faceunlockMode".as_ptr(),
            &mut tag,
        ) == CAMERA_OK
        {
            let mode: i32 = if self.preview.is_some() { 1 } else { 2 };
            (api.set_entry_i32)(self.request, tag, 1, &mode);
        }

        // Allow lower min FPS (8..30) so front camera AE can extend exposure in dark rooms,
        // and bias AE exposure compensation brighter during lockscreen auth for faster convergence.
        let fps_range: [i32; 2] = [8, 30];
        let _ = (api.set_entry_i32)(
            self.request,
            CONTROL_AE_TARGET_FPS_RANGE,
            2,
            fps_range.as_ptr(),
        );
        if self.preview.is_none() {
            let ev: i32 = 4;
            let _ = (api.set_entry_i32)(self.request, CONTROL_AE_EXPOSURE_COMPENSATION, 1, &ev);
        }

        let usage = if self.secure {
            USAGE_PROTECTED
        } else {
            USAGE_CPU_READ_OFTEN
        };
        if (api.reader_new)(
            IMAGE_WIDTH,
            IMAGE_HEIGHT,
            IMAGE_FORMAT_YUV_420_888,
            usage,
            MAX_IMAGES,
            &mut self.reader,
        ) != CAMERA_OK
            || self.reader.is_null()
        {
            camera_fail!("reader_new");
        }
        let listener = ImageListener {
            context: ptr::null_mut(),
            on_image_available: Some(on_image_available),
        };
        if (api.reader_listener)(self.reader, &listener) != CAMERA_OK {
            camera_fail!("reader_listener");
        }

        let mut window = ptr::null_mut();
        if (api.reader_window)(self.reader, &mut window) != CAMERA_OK || window.is_null() {
            camera_fail!("reader_window");
        }
        if (api.output_create)(window, &mut self.output) != CAMERA_OK || self.output.is_null() {
            camera_fail!("output_create");
        }
        if (api.container_add)(self.container, self.output) != CAMERA_OK {
            camera_fail!("container_add");
        }
        if (api.target_create)(window, &mut self.target) != CAMERA_OK || self.target.is_null() {
            camera_fail!("target_create");
        }
        if (api.request_add_target)(self.request, self.target) != CAMERA_OK {
            camera_fail!("request_add_target");
        }
        if let Some(preview) = self.preview.as_ref() {
            let preview_window = preview.as_ptr();
            if (api.output_create)(preview_window, &mut self.preview_output) != CAMERA_OK
                || self.preview_output.is_null()
            {
                camera_fail!("preview_output_create");
            }
            if (api.container_add)(self.container, self.preview_output) != CAMERA_OK {
                camera_fail!("preview_container_add");
            }
            if (api.target_create)(preview_window, &mut self.preview_target) != CAMERA_OK
                || self.preview_target.is_null()
            {
                camera_fail!("preview_target_create");
            }
            if (api.request_add_target)(self.request, self.preview_target) != CAMERA_OK {
                camera_fail!("preview_request_add_target");
            }
        }
        let mut request = self.request;
        let status = (api.create_session)(
            self.device,
            self.container,
            self.request,
            &SessionCallbacks {
                context: ptr::null_mut(),
                on_closed: Some(on_session_closed),
                on_ready: Some(on_session_ready),
                on_active: Some(on_session_active),
            },
            &mut self.session,
        );
        if status != CAMERA_OK || self.session.is_null() {
            logw!(
                "camera build failed: create_session status={status} session={:p}",
                self.session
            );
            return Err(1);
        }
        if (api.set_repeating)(self.session, ptr::null(), 1, &mut request, ptr::null_mut())
            != CAMERA_OK
        {
            camera_fail!("set_repeating_request");
        }
        logi!(
            "camera opened secure={} preview={}",
            self.secure,
            self.preview.is_some()
        );
        Ok(())
    }

    pub fn reader(&self) -> *mut c_void {
        self.reader
    }

    pub fn acquire_latest(&self) -> Option<*mut c_void> {
        unsafe {
            let mut image = ptr::null_mut();
            if (self.api.reader_acquire)(self.reader, &mut image) != CAMERA_OK || image.is_null() {
                return None;
            }
            Some(image)
        }
    }

    pub fn delete_image(&self, image: *mut c_void) {
        unsafe { (self.api.image_delete)(image) };
    }

    /// Copies a non-secure YUV_420_888 image into a contiguous NV12 buffer and
    /// immediately returns the `AImage` buffer to Camera2 so the preview pipeline never stalls.
    pub fn copy_nv12_and_release(&self, image: *mut c_void) -> Option<Vec<u8>> {
        let out = if self.secure {
            None
        } else {
            unsafe {
                YuvImage::from_image(self.api, image).map(|yuv| {
                    let mut data = vec![0u8; ((yuv.width * yuv.height * 3) / 2) as usize];
                    yuv.to_nv12(&mut data);
                    data
                })
            }
        };
        self.delete_image(image);
        out
    }

    pub unsafe fn process(&self, image: *mut c_void) -> Option<(u32, u32)> {
        if self.secure {
            let mut buffer = ptr::null_mut();
            if (self.api.image_get_hardware_buffer)(image, &mut buffer) != CAMERA_OK
                || buffer.is_null()
            {
                return None;
            }
            let handle = (self.api.hardware_buffer_native_handle)(buffer);
            if handle.is_null() {
                return None;
            }
            let fd = *handle.add(3);
            if fd < 0 {
                return None;
            }
            Some(crate::unlock::process_frame_with_secure_fd(fd))
        } else {
            let yuv = YuvImage::from_image(self.api, image)?;
            let mut data = vec![0u8; ((yuv.width * yuv.height * 3) / 2) as usize];
            yuv.to_nv12(&mut data);
            Some(crate::unlock::process_frame_with_no_secure(&mut data))
        }
    }

    pub fn shutdown(&mut self) {
        if self.closed {
            return;
        }
        self.closed = true;
        unsafe {
            let api = self.api;
            if !self.session.is_null() {
                (api.stop_repeating)(self.session);
                (api.session_close)(self.session);
                self.session = ptr::null_mut();
            }
            if !self.target.is_null() {
                (api.target_free)(self.target);
                self.target = ptr::null_mut();
            }
            if !self.preview_target.is_null() {
                (api.target_free)(self.preview_target);
                self.preview_target = ptr::null_mut();
            }
            if !self.output.is_null() {
                (api.output_free)(self.output);
                self.output = ptr::null_mut();
            }
            if !self.preview_output.is_null() {
                (api.output_free)(self.preview_output);
                self.preview_output = ptr::null_mut();
            }
            if !self.reader.is_null() {
                (api.reader_delete)(self.reader);
                self.reader = ptr::null_mut();
            }
            if !self.container.is_null() {
                (api.container_free)(self.container);
                self.container = ptr::null_mut();
            }
            if !self.request.is_null() {
                (api.request_free)(self.request);
                self.request = ptr::null_mut();
            }
            if !self.device.is_null() {
                (api.device_close)(self.device);
                self.device = ptr::null_mut();
            }
            if !self.manager.is_null() {
                (api.manager_delete)(self.manager);
                self.manager = ptr::null_mut();
            }
        }
        CAMERA_BUSY.store(false, Ordering::SeqCst);
    }
}

impl Drop for Camera {
    fn drop(&mut self) {
        self.shutdown();
    }
}

struct Plane {
    data: *mut u8,
    len: i32,
    pixel_stride: i32,
    row_stride: i32,
}

struct YuvImage {
    width: i32,
    height: i32,
    y: Plane,
    u: Plane,
    v: Plane,
}

impl YuvImage {
    #[allow(unsafe_op_in_unsafe_fn)]
    unsafe fn from_image(api: &Api, image: *mut c_void) -> Option<Self> {
        let mut format = 0;
        if (api.image_get_format)(image, &mut format) != CAMERA_OK
            || format != IMAGE_FORMAT_YUV_420_888
        {
            return None;
        }
        let mut width = 0;
        let mut height = 0;
        let mut planes = 0;
        if (api.image_get_width)(image, &mut width) != CAMERA_OK
            || (api.image_get_height)(image, &mut height) != CAMERA_OK
            || (api.image_get_plane_count)(image, &mut planes) != CAMERA_OK
            || planes != 3
        {
            return None;
        }
        let mut data = [ptr::null_mut(); 3];
        let mut len = [0i32; 3];
        let mut pixel_stride = [0i32; 3];
        let mut row_stride = [0i32; 3];
        for index in 0..3usize {
            if (api.image_get_plane_data)(
                image,
                index as i32,
                &mut data[index],
                &mut len[index],
            ) != CAMERA_OK
                || (api.image_get_pixel_stride)(
                    image,
                    index as i32,
                    &mut pixel_stride[index],
                ) != CAMERA_OK
                || (api.image_get_row_stride)(image, index as i32, &mut row_stride[index])
                    != CAMERA_OK
            {
                return None;
            }
        }
        if pixel_stride[0] != 1
            || pixel_stride[1] != pixel_stride[2]
            || row_stride[1] != row_stride[2]
            || data[0].is_null()
            || data[1].is_null()
            || data[2].is_null()
        {
            return None;
        }
        Some(Self {
            width,
            height,
            y: Plane {
                data: data[0],
                len: len[0],
                pixel_stride: pixel_stride[0],
                row_stride: row_stride[0],
            },
            u: Plane {
                data: data[1],
                len: len[1],
                pixel_stride: pixel_stride[1],
                row_stride: row_stride[1],
            },
            v: Plane {
                data: data[2],
                len: len[2],
                pixel_stride: pixel_stride[2],
                row_stride: row_stride[2],
            },
        })
    }

    fn to_nv12(&self, out: &mut [u8]) {
        let width = self.width.max(0);
        let height = self.height.max(0);
        let y_size = (width * height) as usize;
        for row in 0..height {
            let src_offset = row * self.y.row_stride;
            if src_offset < 0 || src_offset as usize >= self.y.len as usize {
                break;
            }
            let available = self.y.len - src_offset;
            let count = width.min(available).max(0) as usize;
            unsafe {
                ptr::copy_nonoverlapping(
                    self.y.data.offset(src_offset as isize),
                    out.as_mut_ptr().add(row as usize * width as usize),
                    count,
                );
            }
        }
        let uv_rows = height / 2;
        let mut dst = y_size;
        for row in 0..uv_rows {
            let u_offset = row * self.u.row_stride;
            let v_offset = row * self.v.row_stride;
            if u_offset < 0
                || v_offset < 0
                || u_offset as usize >= self.u.len as usize
                || v_offset as usize >= self.v.len as usize
            {
                break;
            }
            let u_available = self.u.len - u_offset;
            let v_available = self.v.len - v_offset;
            let count = (width / 2).min(u_available / self.u.pixel_stride.max(1))
                .min(v_available / self.v.pixel_stride.max(1))
                .max(0);
            for index in 0..count {
                let u_index = u_offset + index * self.u.pixel_stride;
                let v_index = v_offset + index * self.v.pixel_stride;
                unsafe {
                    out[dst] = *self.u.data.offset(u_index as isize);
                    out[dst + 1] = *self.v.data.offset(v_index as isize);
                }
                dst += 2;
            }
        }
    }
}
