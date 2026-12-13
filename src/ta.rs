use crate::{logi, logw};
use std::ffi::CString;
use std::fs;
use std::os::raw::{c_char, c_int, c_uint, c_void};
use std::ptr;
use std::slice;
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

/// Marble `libmiface.so` (`mifaced@1.0` HIDL) QSEECom shared buffer layout:
/// total 0x880 bytes = 0x440 request + 0x440 response.
pub const REQUEST_SIZE: usize = 0x440;
pub const RESPONSE_SIZE: usize = 0x440;
const SHARED_BUF_SIZE: usize = REQUEST_SIZE + RESPONSE_SIZE; // 0x880

pub const ION_ADDR_OFFSET: u32 = 0x408;
pub const ION_LEN_OFFSET: usize = 0x410;
pub const PREVIEW_BUFFER_SIZE: u32 = 0x7d000;

const KEYMASTER_SB_SIZE: usize = 0x800;
const KEYMASTER_REQ_SIZE: usize = 0x40;
const KEYMASTER_RSP_SIZE: usize = 0x7c0;
const AUTH_TOKEN_KEY_CMD: u32 = 0x205;
const AUTH_TOKEN_KEY_PARAM: u32 = 0x10;

const CMD_INIT_MODEL: u32 = 0x8001;
const CMD_INIT_PREVIEW_BUF: u32 = 0x800e;
const CMD_INIT_HAT_KEY: u32 = 0x8011;

const FACE_MODEL_PATH: &str = "/vendor/firmware_mnt/image/facemodel.bin";

unsafe extern "C" {
    fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
}

type StartApp = unsafe extern "C" fn(
    *mut *mut c_void,
    *const c_char,
    *const c_char,
    u32,
) -> c_int;
type StartAppV2 = unsafe extern "C" fn(
    *mut *mut c_void,
    *const c_char,
    *const c_void,
    u32,
    u32,
) -> c_int;
type SendCmd =
    unsafe extern "C" fn(*mut c_void, *mut c_void, u32, *mut c_void, u32) -> c_int;
type SendModifiedCmd = unsafe extern "C" fn(
    *mut c_void,
    *mut c_void,
    u32,
    *mut c_void,
    u32,
    *mut QseeIonFdInfo,
) -> c_int;
type SetBandwidth = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type ShutdownApp = unsafe extern "C" fn(*mut *mut c_void) -> c_int;

type CreateDmabufAlloc = unsafe extern "C" fn() -> *mut c_void;
type FreeDmabufAlloc = unsafe extern "C" fn(*mut c_void);
type DmabufHeapAlloc = unsafe extern "C" fn(*mut c_void, *const c_char, usize, c_uint, usize) -> c_int;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct IonFdEntry {
    fd: i32,
    cmd_buf_offset: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct QseeIonFdInfo {
    data: [IonFdEntry; 4],
}

struct Api {
    _lib: *mut c_void,
    start: StartApp,
    start_v2: Option<StartAppV2>,
    send: SendCmd,
    send_modified: Option<SendModifiedCmd>,
    set_bandwidth: Option<SetBandwidth>,
    shutdown: ShutdownApp,
}

unsafe impl Send for Api {}
unsafe impl Sync for Api {}

struct DmabufApi {
    _lib: *mut c_void,
    create: CreateDmabufAlloc,
    free: FreeDmabufAlloc,
    alloc: DmabufHeapAlloc,
}

unsafe impl Send for DmabufApi {}
unsafe impl Sync for DmabufApi {}

static API: OnceLock<Option<Api>> = OnceLock::new();
static DMABUF_API: OnceLock<Option<DmabufApi>> = OnceLock::new();
static TA: Mutex<Option<Ta>> = Mutex::new(None);

fn load_api() -> Option<Api> {
    let mut lib = ptr::null_mut();
    for name in [
        "libQSEEComAPI.so",
        "/vendor/lib64/libQSEEComAPI.so",
        "/odm/lib64/libQSEEComAPI.so",
        "/system/lib64/libQSEEComAPI.so",
    ] {
        let Ok(name) = CString::new(name) else {
            continue;
        };
        let handle = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW) };
        if !handle.is_null() {
            lib = handle;
            break;
        }
    }
    if lib.is_null() {
        logw!("load libQSEEComAPI.so failed");
        return None;
    }
    unsafe {
        let start = libc::dlsym(lib, c"QSEECom_start_app".as_ptr());
        let send = libc::dlsym(lib, c"QSEECom_send_cmd".as_ptr());
        let shutdown = libc::dlsym(lib, c"QSEECom_shutdown_app".as_ptr());
        if start.is_null() || send.is_null() || shutdown.is_null() {
            libc::dlclose(lib);
            return None;
        }
        let start_v2 = libc::dlsym(lib, c"QSEECom_start_app_V2".as_ptr());
        let send_modified = libc::dlsym(lib, c"QSEECom_send_modified_cmd_64".as_ptr());
        let set_bandwidth = libc::dlsym(lib, c"QSEECom_set_bandwidth".as_ptr());
        Some(Api {
            _lib: lib,
            start: std::mem::transmute(start),
            start_v2: if start_v2.is_null() {
                None
            } else {
                Some(std::mem::transmute(start_v2))
            },
            send: std::mem::transmute(send),
            send_modified: if send_modified.is_null() {
                None
            } else {
                Some(std::mem::transmute(send_modified))
            },
            set_bandwidth: if set_bandwidth.is_null() {
                None
            } else {
                Some(std::mem::transmute(set_bandwidth))
            },
            shutdown: std::mem::transmute(shutdown),
        })
    }
}

fn load_dmabuf_api() -> Option<DmabufApi> {
    let mut lib = ptr::null_mut();
    for name in ["libdmabufheap.so", "/vendor/lib64/libdmabufheap.so"] {
        let Ok(name) = CString::new(name) else {
            continue;
        };
        let handle = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW) };
        if !handle.is_null() {
            lib = handle;
            break;
        }
    }
    if lib.is_null() {
        return None;
    }
    unsafe {
        let create = libc::dlsym(lib, c"CreateDmabufHeapBufferAllocator".as_ptr());
        let free = libc::dlsym(lib, c"FreeDmabufHeapBufferAllocator".as_ptr());
        let alloc = libc::dlsym(lib, c"DmabufHeapAlloc".as_ptr());
        if create.is_null() || free.is_null() || alloc.is_null() {
            libc::dlclose(lib);
            return None;
        }
        Some(DmabufApi {
            _lib: lib,
            create: std::mem::transmute(create),
            free: std::mem::transmute(free),
            alloc: std::mem::transmute(alloc),
        })
    }
}

fn api() -> Option<&'static Api> {
    API.get_or_init(load_api).as_ref()
}

fn dmabuf_api() -> Option<&'static DmabufApi> {
    DMABUF_API.get_or_init(load_dmabuf_api).as_ref()
}

fn get_prop(name: &str) -> String {
    let Ok(cname) = CString::new(name) else {
        return String::new();
    };
    let mut buf = [0u8; 92];
    let len = unsafe { __system_property_get(cname.as_ptr(), buf.as_mut_ptr() as *mut c_char) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf8_lossy(&buf[..len as usize]).into_owned()
}

/// Allocates a DMA-BUF backed memory region via `libdmabufheap.so` (same path as `MiFaceUtils::miface_ion_memalloc`).
struct IonBuffer {
    fd: i32,
    ptr: *mut u8,
    len: usize,
}

unsafe impl Send for IonBuffer {}

impl IonBuffer {
    fn alloc(len: usize) -> Option<Self> {
        let dmabuf = dmabuf_api()?;
        let allocator = unsafe { (dmabuf.create)() };
        if allocator.is_null() {
            return None;
        }
        let mut fd = -1;
        for heap in [c"qcom,qseecom", c"qcom,system", c"system"] {
            fd = unsafe { (dmabuf.alloc)(allocator, heap.as_ptr(), len, 0, 0) };
            if fd >= 0 {
                break;
            }
        }
        unsafe { (dmabuf.free)(allocator) };
        if fd < 0 {
            return None;
        }
        let mapped = unsafe {
            libc::mmap(
                ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                fd,
                0,
            )
        };
        if mapped == libc::MAP_FAILED {
            unsafe { libc::close(fd) };
            return None;
        }
        Some(Self {
            fd,
            ptr: mapped as *mut u8,
            len,
        })
    }

    fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}

impl Drop for IonBuffer {
    fn drop(&mut self) {
        if !self.ptr.is_null() && self.len > 0 {
            unsafe { libc::munmap(self.ptr as *mut c_void, self.len) };
        }
        if self.fd >= 0 {
            unsafe { libc::close(self.fd) };
        }
    }
}

struct Ta {
    api: &'static Api,
    handle: *mut c_void,
    req_len: usize,
    rsp_len: usize,
    rsp_offset: usize,
    _preview_ion: Option<IonBuffer>,
}

unsafe impl Send for Ta {}

impl Drop for Ta {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                (self.api.shutdown)(&mut self.handle);
            }
            self.handle = ptr::null_mut();
        }
    }
}

impl Ta {
    fn load(name: &str, sb_size: usize, req_len: usize, rsp_len: usize, rsp_offset: usize) -> Option<Self> {
        let api = api()?;
        let cname = CString::new(name).ok()?;
        for path in [
            "/vendor/firmware_mnt/image",
            "vendor/firmware_mnt/image",
            "/firmware/image",
            "/system/etc/firmware",
        ] {
            let Ok(cpath) = CString::new(path) else {
                continue;
            };
            let mut handle = ptr::null_mut();
            let ret = unsafe {
                (api.start)(
                    &mut handle,
                    cpath.as_ptr(),
                    cname.as_ptr(),
                    sb_size as u32,
                )
            };
            if ret == 0 && !handle.is_null() {
                return Some(Self {
                    api,
                    handle,
                    req_len,
                    rsp_len,
                    rsp_offset,
                    _preview_ion: None,
                });
            }
        }
        if let Some(start_v2) = api.start_v2 {
            for path in [
                "/vendor/firmware_mnt/image",
                "/firmware/image",
                "/system/etc/firmware",
            ] {
                let Ok(image) = fs::read(format!("{path}/{name}.mbn")) else {
                    continue;
                };
                let mut handle = ptr::null_mut();
                let ret = unsafe {
                    start_v2(
                        &mut handle,
                        cname.as_ptr(),
                        image.as_ptr() as *const c_void,
                        image.len() as u32,
                        sb_size as u32,
                    )
                };
                if ret == 0 && !handle.is_null() {
                    return Some(Self {
                        api,
                        handle,
                        req_len,
                        rsp_len,
                        rsp_offset,
                        _preview_ion: None,
                    });
                }
            }
        }
        None
    }

    fn send_raw(&self, request: &[u8], ion_fd: Option<i32>) -> Option<Vec<u8>> {
        let base = unsafe { *(self.handle as *mut *mut u8) };
        if base.is_null() {
            return None;
        }
        let total = self.rsp_offset + self.rsp_len;
        let copy_len = request.len().min(self.req_len);
        unsafe {
            ptr::write_bytes(base, 0, total);
            ptr::copy_nonoverlapping(request.as_ptr(), base, copy_len);
            let response = base.add(self.rsp_offset);
            let ret = if let Some(fd) = ion_fd {
                let send_modified = self.api.send_modified?;
                let mut info = QseeIonFdInfo::default();
                info.data[0] = IonFdEntry {
                    fd,
                    cmd_buf_offset: ION_ADDR_OFFSET,
                };
                if let Some(set_bw) = self.api.set_bandwidth {
                    set_bw(self.handle, 1);
                }
                let r = send_modified(
                    self.handle,
                    base as *mut c_void,
                    self.req_len as u32,
                    response as *mut c_void,
                    self.rsp_len as u32,
                    &mut info,
                );
                if let Some(set_bw) = self.api.set_bandwidth {
                    set_bw(self.handle, 0);
                }
                r
            } else {
                (self.api.send)(
                    self.handle,
                    base as *mut c_void,
                    self.req_len as u32,
                    response as *mut c_void,
                    self.rsp_len as u32,
                )
            };
            if ret != 0 {
                logw!("miface QSEECom send failed ret={ret}");
                return None;
            }
            Some(slice::from_raw_parts(response, self.rsp_len).to_vec())
        }
    }

    fn command(&self, cmd: u32, fill: impl FnOnce(&mut [u8; REQUEST_SIZE])) -> Option<Vec<u8>> {
        let mut req = [0u8; REQUEST_SIZE];
        req[0..4].copy_from_slice(&cmd.to_le_bytes());
        fill(&mut req);
        self.send_raw(&req, None)
    }

    fn command_with_ion(
        &self,
        cmd: u32,
        fd: i32,
        ion_len: u32,
        fill: impl FnOnce(&mut [u8; REQUEST_SIZE]),
    ) -> Option<Vec<u8>> {
        let mut req = [0u8; REQUEST_SIZE];
        req[0..4].copy_from_slice(&cmd.to_le_bytes());
        req[ION_LEN_OFFSET..ION_LEN_OFFSET + 4].copy_from_slice(&ion_len.to_le_bytes());
        fill(&mut req);
        self.send_raw(&req, Some(fd))
    }
}

/// Fetches the HardwareAuthToken HMAC key from `keymaster64` (`0x205`, param `0x10`),
/// matching `MiFaceUtils::initHAT_key()`.
fn auth_token_key() -> Option<Vec<u8>> {
    let km = Ta::load(
        "keymaster64",
        KEYMASTER_SB_SIZE,
        KEYMASTER_REQ_SIZE,
        KEYMASTER_RSP_SIZE,
        KEYMASTER_REQ_SIZE,
    )?;
    let mut req = [0u8; KEYMASTER_REQ_SIZE];
    req[0..4].copy_from_slice(&AUTH_TOKEN_KEY_CMD.to_le_bytes());
    req[4..8].copy_from_slice(&AUTH_TOKEN_KEY_PARAM.to_le_bytes());
    let rsp = km.send_raw(&req, None)?;
    if rsp.len() < 12 {
        return None;
    }
    let status = i32::from_le_bytes(rsp[0..4].try_into().ok()?);
    let offset = u32::from_le_bytes(rsp[4..8].try_into().ok()?) as usize;
    let length = u32::from_le_bytes(rsp[8..12].try_into().ok()?) as usize;
    if status != 0 || length == 0 || offset.checked_add(length)? > rsp.len() {
        logw!("keymaster64 get auth token key failed status={status} off={offset} len={length}");
        return None;
    }
    Some(rsp[offset..offset + length].to_vec())
}

fn init_locked(slot: &mut Option<Ta>) -> bool {
    if slot.is_some() {
        return true;
    }
    let device = get_prop("ro.product.odm.device");
    let ta_name = if device == "cetus" {
        "seccammi"
    } else {
        "seccammil"
    };
    let Some(mut ta) = Ta::load(ta_name, SHARED_BUF_SIZE, REQUEST_SIZE, RESPONSE_SIZE, REQUEST_SIZE)
    else {
        logw!("load {ta_name} TA failed (device={device})");
        return false;
    };
    logi!("{ta_name} TA loaded (device={device})");

    // 1. Exchange HAT HMAC key (0x8011)
    let mut key = None;
    for attempt in 1..=5 {
        if let Some(k) = auth_token_key() {
            key = Some(k);
            break;
        }
        logw!("auth token key attempt {attempt} failed");
        thread::sleep(Duration::from_millis(200));
    }
    let Some(key) = key else {
        logw!("failed to get HAT key from keymaster64");
        return false;
    };
    if key.len() > REQUEST_SIZE - 8 {
        return false;
    }
    let Some(rsp) = ta.command(CMD_INIT_HAT_KEY, |req| {
        req[4..8].copy_from_slice(&(key.len() as u32).to_le_bytes());
        req[8..8 + key.len()].copy_from_slice(&key);
    }) else {
        return false;
    };
    if i32::from_le_bytes(rsp[0..4].try_into().unwrap_or([1; 4])) != 0 {
        logw!("initHAT_key (0x8011) TA rejected key");
        return false;
    }

    // 2. Load face model (0x8001) if present
    if let Ok(model_bytes) = fs::read(FACE_MODEL_PATH) {
        if let Some(mut ion) = IonBuffer::alloc(model_bytes.len()) {
            ion.as_mut_slice().copy_from_slice(&model_bytes);
            if let Some(rsp) = ta.command_with_ion(CMD_INIT_MODEL, ion.fd, model_bytes.len() as u32, |_| {}) {
                let st = i32::from_le_bytes(rsp[0..4].try_into().unwrap_or([1; 4]));
                logi!("initModel (0x8001) status={st} size={}", model_bytes.len());
            }
        } else {
            logw!("initModel ION alloc failed");
        }
    } else {
        logw!("face model {FACE_MODEL_PATH} not found; skipping 0x8001");
    }

    // 3. Init preview shared buffer (0x800e)
    if let Some(ion) = IonBuffer::alloc(PREVIEW_BUFFER_SIZE as usize) {
        if let Some(rsp) = ta.command_with_ion(CMD_INIT_PREVIEW_BUF, ion.fd, PREVIEW_BUFFER_SIZE, |_| {}) {
            let st = i32::from_le_bytes(rsp[0..4].try_into().unwrap_or([1; 4]));
            logi!("initPreviewBuffer (0x800e) status={st}");
            if st == 0 {
                ta._preview_ion = Some(ion);
            }
        }
    }

    *slot = Some(ta);
    true
}

pub fn init() -> bool {
    let mut slot = TA.lock().unwrap_or_else(|e| e.into_inner());
    init_locked(&mut slot)
}

pub fn ready() -> bool {
    let mut slot = TA.lock().unwrap_or_else(|e| e.into_inner());
    slot.is_some() || init_locked(&mut slot)
}

pub fn command(
    cmd: u32,
    fill: impl FnOnce(&mut [u8; REQUEST_SIZE]),
) -> Option<Vec<u8>> {
    let mut slot = TA.lock().unwrap_or_else(|e| e.into_inner());
    if !init_locked(&mut slot) {
        return None;
    }
    slot.as_ref()?.command(cmd, fill)
}

pub fn command_with_ion(
    cmd: u32,
    fd: i32,
    ion_len: u32,
    fill: impl FnOnce(&mut [u8; REQUEST_SIZE]),
) -> Option<Vec<u8>> {
    let mut slot = TA.lock().unwrap_or_else(|e| e.into_inner());
    if !init_locked(&mut slot) {
        return None;
    }
    slot.as_ref()?.command_with_ion(cmd, fd, ion_len, fill)
}

/// Sends a userspace frame buffer to the TA by staging it into a temporary DMA-BUF ION buffer.
pub fn command_with_userspace_ion(
    cmd: u32,
    data: &[u8],
    fill: impl FnOnce(&mut [u8; REQUEST_SIZE]),
) -> Option<Vec<u8>> {
    let mut ion = IonBuffer::alloc(data.len().max(PREVIEW_BUFFER_SIZE as usize))?;
    ion.as_mut_slice()[..data.len()].copy_from_slice(data);
    command_with_ion(cmd, ion.fd, data.len() as u32, fill)
}
