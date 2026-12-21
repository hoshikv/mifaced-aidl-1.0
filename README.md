# mifaced-aidl-marble

A Rust implementation of the Android Face HAL (AIDL V3) and the Xiaomi
`IMiSecCam` HAL for the Xiaomi `marble` platform, with OPlus/ColorOS
compatibility.

The executable replaces the stock `/odm/bin/hw/mifaced` and provides two Binder
services:

- `android.hardware.biometrics.face.IFace/default`
- `vendor.xiaomi.hardware.seccam.IMiSecCam/default`

It drives the front camera through the Camera2 NDK, converts frames to NV12 in
userspace, and runs face enrollment and matching through the HyperOS SenseTime
OpenCL GPU engine (`libstfaceunlockocl.so`), loaded at runtime with
`dlopen`/`dlsym`. The resulting `HardwareAuthToken` is reported back to the
Android biometric stack.

The implementation is a single Rust binary. No C++, JNI, HIDL, Soong module, or
AIDL compiler is required at build time; the generated AIDL bindings are checked
into `src/`.

> **Note**: The repository originally targeted the reverse-engineered
> `seccammil` `0x80xx` QSEECom TA protocol from `marble`'s
> `/vendor/lib64/libmiface.so` (`mifaced@1.0` HIDL). Recognition now runs in
> userspace through the SenseTime engine; `src/ta.rs` keeps the QSEECom TA
> transport code, but it is not wired into the active HAL path. Stock `marble`
> `/vendor/firmware_mnt/image/` does not include `seccammil.mdt` or
> `facemodel.bin`.

## Scope and status

| Area | Status |
| --- | --- |
| `IFace` / `ISession` V3 | Implemented |
| Enrollment + preview | Implemented |
| Authentication + HAT | Implemented (userspace token, zero MAC) |
| Enrollment enumeration/removal | Implemented |
| Features / authenticator ID | Implemented |
| Lockout (timed/permanent) | Not enforced |
| Camera2 non-secure frames | Implemented |
| SenseTime OpenCL GPU engine | Implemented (runtime `dlopen`) |
| Low-light authentication boost | Implemented (heuristic) |
| `IMiSecCam` | Compatibility stub |
| QSEECom `seccammil` `0x80xx` transport | Retained in `src/ta.rs`, inactive |
| Proprietary engine library | Not included |

This repository contains only the non-secure-side HAL. The
`libstfaceunlockocl.so` engine library, camera provider, and vendor libraries
are proprietary components already present on the target device. The HAL must
run on a system whose firmware exposes a compatible SenseTime engine and
Camera2 NDK.

## Architecture

```text
┌─────────────────────────────────────────────────────────────────────┐
│ Android framework (ColorOS / HyperOS)                               │
│  FaceService / Settings / Keyguard / FaceEnrollNewActivity          │
│    │ Binder: IFace, ISession, ISessionCallback                      │
│    │ Binder: IMiSecCam (compatibility)                              │
└────┼────────────────────────────────────────────────────────────────┘
     │
┌────▼────────────────────────────────────────────────────────────────┐
│ /odm/bin/hw/mifaced (this project)                                  │
│                                                                     │
│  main.rs ──── registers Binder services, joins thread pool          │
│  service.rs ─ IFace / ISession state machine, callbacks, workers    │
│  unlock.rs ── HAL-to-engine shim, status codes, HAT construction    │
│  engine.rs ── SenseTime OpenCL GPU engine binding, template storage │
│  camera.rs ── Camera2 NDK FFI, image reader, preview surface        │
│  seccam.rs ── IMiSecCam Binder endpoint                             │
│  ta.rs ────── QSEECom/seccammil transport (inactive)                │
└────┬──────────────────────────────┬─────────────────────────────────┘
     │ dlopen/dlsym                  │ dlopen/dlsym (ta.rs, inactive)
     │                              │
┌────▼──────────────────┐   ┌───────▼─────────────────────────────────┐
│ libcamera2ndk_vendor  │   │ libQSEEComAPI + libdmabufheap           │
│ libmediandk           │   │                                         │
│ libnativewindow       │   │  seccammil / keymaster64 TAs            │
│                       │   │  (not used by the active path)          │
│ Front camera,          │   └────────────────────────────────────────┘
│ NV12 frames           │
└─────┬─────────────────┘
      │ in-process call (dlopen)
┌─────▼────────────────────────────────────────────────────────────────┐
│ libstfaceunlockocl.so (SenseTime HyperOS FaceAuth engine)           │
│  license check, templates, enroll, unlock, GPU inference            │
│  storage: /data/vendor_de/<user>/facedata                           │
└──────────────────────────────────────────────────────────────────────┘
```

Face templates and matching live inside the vendor SenseTime engine, which runs
in the same process as the HAL. The HAL forwards raw NV12 frames to it and
reports match results plus a synthesized `HardwareAuthToken` to the framework.

## Runtime model

`src/main.rs`:

1. Starts logcat output under the `oplus-miface` tag.
2. Optionally opens the secure camera once when `/data/local/tmp/camtest`
   exists.
3. Sets the Binder thread-pool limit to `0` (platform default).
4. Calls `Face::init()`, which calls `unlock::init()` → `engine::init()`.
5. Registers `IFace/default` and `IMiSecCam/default`.
6. Joins the Binder thread pool.

The engine is initialized during `Face::init()`: it loads
`libstfaceunlockocl.so`, validates the embedded SenseTime license, initializes
the engine against the active user's storage directory, queries enrolled face
IDs, and generates an authenticator ID if faces exist and none was stored. If
initialization fails, the service is still registered; most engine entry points
retry initialization lazily on the next call.

Each `createSession` creates one `Session` object with its own state
(`Idle`, `Busy`, `Closed`) and callback. Long-running enrollment and
authentication operations run on named worker threads (`face-enroll`,
`face-authenticate`); enrollment also spawns a `face-enroll-st` inference
worker, and a short-lived `face-preview-hold` thread keeps the preview alive
after a successful enrollment.

Global resources are serialized:

- The SenseTime engine is protected by a process-wide `Mutex`.
- The camera is protected by a process-wide busy flag; only one camera session
  can be open at a time. A single parked spare camera can be reused for a quick
  retry or a follow-up operation.

## Repository layout

Every tracked path is listed below. The local `.cargo/config.toml` is ignored.

```text
.
├── aidl
│   └── vendor
│       └── xiaomi
│           └── hardware
│               └── seccam
│                   ├── IMiSecCam.aidl
│                   └── IMiSecCamCallback.aidl
├── src
│   ├── bin
│   │   ├── ext_cmd.rs
│   │   └── test_client.rs
│   ├── gen
│   │   ├── android
│   │   │   └── hardware
│   │   │       ├── biometrics
│   │   │       │   ├── common
│   │   │       │   │   ├── AuthenticateReason.rs
│   │   │       │   │   ├── CommonProps.rs
│   │   │       │   │   ├── ComponentInfo.rs
│   │   │       │   │   ├── DisplayState.rs
│   │   │       │   │   ├── ICancellationSignal.rs
│   │   │       │   │   ├── OperationContext.rs
│   │   │       │   │   ├── OperationReason.rs
│   │   │       │   │   ├── SensorStrength.rs
│   │   │       │   │   └── WakeReason.rs
│   │   │       │   └── face
│   │   │       │       ├── AcquiredInfo.rs
│   │   │       │       ├── AuthenticationFrame.rs
│   │   │       │       ├── BaseFrame.rs
│   │   │       │       ├── Cell.rs
│   │   │       │       ├── EnrollmentFrame.rs
│   │   │       │       ├── EnrollmentStage.rs
│   │   │       │       ├── EnrollmentStageConfig.rs
│   │   │       │       ├── EnrollmentType.rs
│   │   │       │       ├── Error.rs
│   │   │       │       ├── FaceSensorType.rs
│   │   │       │       ├── Feature.rs
│   │   │       │       ├── IFace.rs
│   │   │       │       ├── ISession.rs
│   │   │       │       ├── ISessionCallback.rs
│   │   │       │       └── SensorProps.rs
│   │   │       ├── common
│   │   │       │   ├── Ashmem.rs
│   │   │       │   ├── MappableFile.rs
│   │   │       │   └── NativeHandle.rs
│   │   │       └── keymaster
│   │   │           ├── HardwareAuthToken.rs
│   │   │           ├── HardwareAuthenticatorType.rs
│   │   │           ├── SecurityLevel.rs
│   │   │           ├── Timestamp.rs
│   │   │           └── VerificationToken.rs
│   │   └── vendor
│   │       └── xiaomi
│   │           └── hardware
│   │               └── seccam
│   │                   ├── IMiSecCam.rs
│   │                   └── IMiSecCamCallback.rs
│   ├── camera.rs
│   ├── engine.rs
│   ├── lib.rs
│   ├── log.rs
│   ├── main.rs
│   ├── seccam.rs
│   ├── service.rs
│   ├── st_license.txt
│   ├── ta.rs
│   └── unlock.rs
├── vendor
│   └── binder_ndk_sys
│       ├── src
│       │   ├── include_cpp
│       │   │   └── android
│       │   │       ├── binder_auto_utils.h
│       │   │       ├── binder_enums.h
│       │   │       ├── binder_interface_utils.h
│       │   │       ├── binder_internal_logging.h
│       │   │       ├── binder_parcel_utils.h
│       │   │       ├── binder_parcelable_utils.h
│       │   │       └── binder_to_string.h
│       │   ├── include_ndk
│       │   │   └── android
│       │   │       ├── binder_ibinder.h
│       │   │       ├── binder_ibinder_jni.h
│       │   │       ├── binder_parcel.h
│       │   │       ├── binder_parcel_jni.h
│       │   │       └── binder_status.h
│       │   ├── include_platform
│       │   │   └── android
│       │   │       ├── binder_ibinder_platform.h
│       │   │       ├── binder_libbinder.h
│       │   │       ├── binder_manager.h
│       │   │       ├── binder_parcel_platform.h
│       │   │       ├── binder_process.h
│       │   │       ├── binder_shell.h
│       │   │       └── binder_stability.h
│       │   ├── BinderBindings.hpp
│       │   ├── lib.rs
│       │   └── symbols.txt
│       ├── Cargo.toml
│       ├── Cargo.toml.orig
│       └── build.rs
├── .gitignore
├── Cargo.lock
├── Cargo.toml
├── README.md
└── build.sh
```

Path responsibilities:

| Path | Purpose |
| --- | --- |
| `aidl/vendor/xiaomi/hardware/seccam/IMiSecCam.aidl` | Xiaomi secure-camera Binder interface |
| `aidl/vendor/xiaomi/hardware/seccam/IMiSecCamCallback.aidl` | Secure-camera frame callback |
| `build.sh` | Android NDK cross-compile helper |
| `src/main.rs` | Process entry point, Binder service registration |
| `src/lib.rs` | Module graph and AIDL-generated module re-exports |
| `src/service.rs` | `IFace` / `ISession`, session state, workers, callbacks |
| `src/unlock.rs` | HAL-to-engine shim, status constants, HAT construction |
| `src/engine.rs` | SenseTime OpenCL GPU engine FFI, template metadata, low-light boost |
| `src/camera.rs` | Camera2 NDK FFI, image reader, preview `NativeHandle`, camera reuse |
| `src/ta.rs` | QSEECom / `seccammil` `0x80xx` transport (retained, inactive) |
| `src/seccam.rs` | `IMiSecCam` compatibility service |
| `src/log.rs` | `logd!`/`logi!`/`logw!`/`loge!` macros over `__android_log_print` |
| `src/st_license.txt` | SenseTime FaceAuth license blob embedded with `include_str!` |
| `src/bin/ext_cmd.rs` | Engine initialization, challenge, feature, and identity probe |
| `src/bin/test_client.rs` | AIDL `IFace`/`ISession` smoke client |
| `src/gen/android/` | Checked-in AIDL-generated biometric/keymaster/common types |
| `src/gen/vendor/xiaomi/hardware/seccam/` | Checked-in AIDL-generated seccam types |
| `vendor/binder_ndk_sys/` | Patched Binder NDK bindings and target stub build |
| `Cargo.toml` | Crate manifest, release profile, local `binder_ndk_sys` patch |
| `Cargo.lock` | Reproducible dependency versions |

The `target/` directory is build output and is not tracked.

## Face HAL implementation

### Sensor properties

`getSensorProps()` returns one RGB sensor:

| Property | Value |
| --- | --- |
| `sensorId` | `8` |
| `sensorStrength` | `CONVENIENCE` |
| `maxEnrollmentsPerUser` | `2` |
| `sensorType` | `RGB` |
| `halControlsPreview` | `true` |
| `previewDisplayId` | `0` |
| `enrollPreviewWidth` | `480` |
| `enrollPreviewHeight` | `640` |
| `enrollTranslationX` | `100.0` |
| `enrollTranslationY` | `50.0` |
| `enrollPreviewScale` | `1.0` |
| `supportsDetectInteraction` | `false` |

Two component-info records are advertised: `mi_front_sensor` with hardware
version `mi-front`, firmware version `1.0.0`, serial `00000001`, and
`mi_face_algo` with software version `3.0.0`. These values are static properties
of this HAL, not a live firmware query.

`createSession(sensorId, userId, callback)` activates the user in the engine
(`engine::set_active_user`), which may deinitialize and reinitialize the engine
when switching users, and writes `persist.vendor.security.securecamera=false`.
The HAL always uses non-secure camera frames because matching runs in
userspace.

### Session operation map

| AIDL method | Behavior |
| --- | --- |
| `generateChallenge` | Random 63-bit challenge (stored, not enforced) |
| `revokeChallenge` | Clears the active challenge; echoes revoked value |
| `getEnrollmentConfig` | Returns an empty list |
| `enroll` | Engine enroll reset, opens camera, processes frames, returns face ID |
| `authenticate` | Engine auth start, opens camera, matches frames, returns HAT |
| `detectInteraction` | Unsupported; reports `UNABLE_TO_PROCESS` |
| `enumerateEnrollments` | Engine template info; callback with 1-based face ID list |
| `removeEnrollments` | Deletes faces in the engine; callback with removed IDs |
| `getFeatures` | Requires at least one enrolled face; returns persisted bits |
| `setFeature` | Requires at least one enrolled face; HAT ignored; persists bit |
| `getAuthenticatorId` | Random authenticator ID when enrolled faces exist |
| `invalidateAuthenticatorId` | Generates a new ID when enrolled faces exist |
| `resetLockout` | Always succeeds (no-op); HAT ignored |
| `close` | Stops preview hold, marks the session closed, emits `onSessionClosed` |
| `*WithContext` | Delegates to the non-context implementation |
| `onContextChanged` | No-op |

Session operations are serialized by `Session::begin()`. If the state is not
`Idle`, the HAL retries up to six times with increasing 150 ms delays. A closed
session rejects new work. All work paths restore the state to `Idle` on
completion unless the session was closed.

Vendor error codes used by this HAL:

- `0x7d1` — session state machine error
- `0x7d4` — camera open error (returned as `Error::VENDOR`, vendor code `0x7d4`,
  when authentication fails to open a disconnected camera)

### Enrollment flow

1. The framework calls `enroll(hat, enrollmentType, features, previewSurface)`.
2. Any background preview-hold thread from a previous enrollment is stopped.
3. The HAL calls `unlock::enroll_start()`, which resets the engine, sets the
   face orientation, and switches the engine into enrolling mode. Success is
   reported as `0x778899`.
4. The preview `NativeHandle` is converted into a duplicated-fd
   `native_handle_t` buffer; an invalid preview surface logs a warning and
   enrollment continues without preview.
5. `run_enroll` opens the front camera (non-secure) with the optional preview
   output. If opening fails, `UNABLE_TO_PROCESS` is reported.
6. A `face-enroll-st` worker thread runs SenseTime enrollment off the frame
   loop. Each captured frame is drained from the `ImageReader` immediately; if
   the worker is idle, YUV420_888 is converted to NV12 and sent over a bounded
   channel, otherwise the image is deleted. This keeps the ColorOS preview
   stream from stalling during GPU inference.
7. For each frame result:
   - SenseTime status `0` or `201` finishes enrollment and yields a 1-based
     Android face ID (`st_face_id + 1`).
   - Status `202` means "still enrolling" and maps to a good hint.
   - Other statuses map to ColorOS help codes (see the engine section).
8. ColorOS progress callbacks are paced in the HAL: the first processed frame
   emits `onEnrollmentProgress(0, 5)` and then `(0, 4)`; remaining progress steps
   are emitted at increasing `350 ms × step` elapsed-time milestones. When the
   engine finishes, the HAL steps
   any remaining progress `4 → 3 → 2 → 1` at 320 ms intervals while
   continuously draining camera frames, matching the ColorOS enrollment ring
   animation and live preview.
9. `EnrollmentFrame` callbacks use `stage: FIRST_FRAME_RECEIVED` for every
   in-progress frame, `acquiredInfo` set to an OPlus/ColorOS help code, and the
   raw SenseTime hint stored in `vendorCode`.
10. `run_enroll` finishes with `enroll_end()`, joins the inference worker, and
    reads the enrolled face ID. A missing ID is reported as failure
    (`0x876543`).
11. On success the HAL restores session state **before** calling
    `onEnrollmentProgress(enrollmentId, 0)` so follow-up
    `revokeChallenge` / `invalidateAuthenticatorId` / `authenticate` calls do not
    hit state errors. The camera is then handed to a background
    `face-preview-hold` thread for 2500 ms, which keeps draining frames so the
    ColorOS `FaceEnrollNewActivity` completion animation has a live preview; the
    camera is closed when the hold ends or is cancelled.
12. On failure, cancellation, or timeout the camera is parked (if there was no
    camera error) instead of closed, so a retry can reuse the same running
    camera and the preview surface keeps a producer, avoiding a green frame in
    ColorOS. If the camera itself errored, it is dropped.

Enrollment timeout is 60 seconds. Error mapping: camera error → `HW_UNAVAILABLE`,
timeout → `TIMEOUT`, cancel → `CANCELED`, otherwise `UNABLE_TO_PROCESS`.

### Authentication flow

1. The framework calls `authenticate(operationId)`.
2. Any preview-hold thread is stopped. The HAL calls
   `unlock::authenticate_start()`, which resets the engine, sets orientation,
   and requires at least one enrolled face. If no face is enrolled, the start
   fails and `UNABLE_TO_PROCESS` is reported.
3. The HAL starts a `face-authenticate` worker thread. The legacy TA lockout
   results (`AUTHENTICATE_SUCCESS` → `onLockoutTimed`, `AUTHENTICATE_RETRY` →
   `onLockoutPermanent`) are still handled in `service.rs`, but the SenseTime
   engine never returns them.
4. The front camera is opened without a preview surface. Because the preview
   surface is absent, the camera request sets the vendor tag to mode `2` and
   applies AE exposure compensation `+2`.
5. Frames are acquired, converted to NV12, processed by the SenseTime engine,
   and released immediately. Authentication timeout is 5 seconds.
6. In-progress results emit `onAuthenticationFrame` with throttling (on hint
   change or at most every 200 ms). Engine success ends the frame loop and
   records the matched face ID.
7. `authenticate_end()` asks the engine for the matched face ID, resets the
   engine, and builds a `HardwareAuthToken`:
   - `challenge`: engine operation ID (currently started with `0`)
   - `userId`: the active session user
   - `authenticatorId`: stored authenticator ID
   - `authenticatorType`: `NONE`
   - `timestamp.milliSeconds`: current wall clock time
   - `mac`: 32 zero bytes
8. The HAL notifies the framework **before** closing the Camera2 session, so
   the lockscreen unlocks immediately instead of waiting for
   `ACameraDevice_close`. Then the camera is dropped and session state restored.

Authentication results: camera error → `HW_UNAVAILABLE`, cancel → `CANCELED`,
timeout → `TIMEOUT`, engine failure or missing token →
`onAuthenticationFailed`, success → `onAuthenticationSucceeded(enrollmentId,
hat)`. The HAT is synthesized in userspace; its MAC is not produced or verified
by Keymaster.

### Success-hold, preview parking, and buffer draining

The image reader is created with `maxImages = 8`. If the HAL stops draining
`AImageReader_acquireLatestImage` while the camera remains active, the producer
eventually blocks when all reader slots are full. All wait loops therefore
include explicit acquire/delete draining, and the post-enrollment preview hold
runs:

```text
wait for frame or hold deadline (50 ms slices, 2500 ms total)
while acquireLatestImage() succeeds:
    delete image
```

`Camera::park()` keeps the repeating request active and stores the camera in a
process-wide spare slot. The next `Camera::open*` reuses it when the secure flag
and preview handle integer payload match after resuming the repeating request;
a generation counter expires a parked camera after 30 seconds.

## SenseTime engine (`src/engine.rs`)

The recognition engine is the HyperOS SenseTime OpenCL GPU library, loaded
lazily on first use.

### Library loading and symbols

Library search order (`RTLD_NOW | RTLD_LOCAL`):

1. `/odm/lib64/libstfaceunlockocl.so`
2. `/vendor/lib64/libstfaceunlockocl.so`
3. `libstfaceunlockocl.so`

Resolved symbols:

| Symbol | Required | Purpose |
| --- | --- | --- |
| `st_face_init_license` | yes | Load and validate embedded SenseTime license |
| `st_auth_init` | yes | Initialize engine with a storage directory |
| `st_auth_deinit` | yes | Deinitialize engine on user switch |
| `st_auth_set_gpu_priority` | no | Request GPU priority `1` |
| `st_auth_set_face_orientation` | yes | Set orientation (`8` = `RIGHT`) |
| `st_auth_enroll` | yes | Enroll a frame |
| `st_auth_unlock` | yes | Match a frame |
| `st_auth_reset` | yes | Reset per-operation state |
| `st_auth_delete_face` | yes | Delete one template by 0-based SenseTime ID |
| `st_auth_delete_all_face` | yes | Delete all templates |
| `st_auth_get_template_info` | yes | Enumerate stored templates |
| `st_auth_release_template_info` | yes | Release template info |
| `st_auth_get_last_unlock_id` | yes | Read the matched 0-based face ID |
| `st_auth_get_version` | no | Log engine version |

### License and initialization

`src/st_license.txt` is embedded at compile time and passed to
`st_face_init_license`; return code `0` is required. A failed license check
disables the engine until the next retry.

Initialization runs once per engine state (and again after switching users):

1. Resolve the user's storage directory:
   - `/data/vendor_de/<user_id>/facedata`, falling back to
   - `/data/vendor/facedata/user_<user_id>` if creation fails.
2. Create the directory and request GPU priority if the optional symbol exists.
3. Call `st_auth_init(storage_dir, 0)`.
4. Log the engine version when available.
5. Call `st_auth_set_face_orientation(8)`.

Orientation `8` corresponds to HyperOS `FaceOrientation::RIGHT`: marble's front
sensor is mounted at 270°, portrait display rotation is 0°, and HyperOS computes
`(720 - 270) % 360 = 90°`.

All engine entry points take a process-wide `Mutex`. The engine state holds the
active mode (`Idle`, `Enrolling`, `Authenticating`), user ID, storage directory,
authenticator ID, feature mask, active challenge, matched face ID, operation
ID, frame counter, and a reusable luma buffer for low-light boosting.

### Template metadata and face IDs

The engine library owns the face templates in its storage directory. The HAL
persists only a small metadata file, `st_meta.bin`:

| Offset | Size | Field |
| --- | --- | --- |
| `0` | 8 | magic `STMFACE1` |
| `8` | 8 | `authenticator_id` (i64 LE) |
| `16` | 4 | `features_mask` (u32 LE) |

Writes go to `st_meta.bin.tmp` and are atomically renamed. If the template list
becomes empty, `authenticator_id` is reset to `0`.

HyperOS maps SenseTime's 0-based `face_id` to 1-based Android face IDs, and this
HAL does the same:

- Enumeration: `android_id = st_face_id + 1`
- Deletion: `id <= 0` deletes all faces; otherwise `st_auth_delete_face(id - 1)`
- Authentication: `st_auth_get_last_unlock_id` + 1 (fallback `1`)

### Status-to-hint mapping

SenseTime status codes are mapped to Android/ColorOS `AcquiredInfo` hint codes:

| SenseTime rc | Hint | Meaning |
| --- | --- | --- |
| `0`, `201` | `HINT_GOOD` (`0`) | Success / operation finished |
| `202` | `HINT_GOOD` (`0`) | Enrollment needs more frames |
| `1` | `HINT_NOT_DETECTED` (`11`) | No face detected |
| `2` | `HINT_TOO_BRIGHT` (`2`) | Scene too bright |
| `3` | `HINT_TOO_DARK` (`3`) | Scene too dark |
| `4` | `HINT_BLURRY` (`12`) | Image blurry |
| `5` | `HINT_TOO_CLOSE` (`4`) | Face too close |
| `6` | `HINT_TOO_FAR` (`5`) | Face too far |
| `7` | `HINT_FACE_TOO_HIGH` (`6`) | Face too high |
| `8` | `HINT_FACE_TOO_LOW` (`7`) | Face too low |
| `9` | `HINT_FACE_TOO_LEFT` (`9`) | Face too far left |
| `10` | `HINT_FACE_TOO_RIGHT` (`8`) | Face too far right |
| other | `HINT_NOT_DETECTED` (`11`) | Unknown status |

For authentication frames, the HAL maps `2`, `3`, and `11` directly to
`TOO_BRIGHT`, `TOO_DARK`, and `NOT_DETECTED`; any other code is reported as
`AcquiredInfo::VENDOR` with the raw code in `vendorCode`.

### Enrollment in the engine

- `enroll_start()` ensures initialization, calls `st_auth_reset`, sets
  orientation `8`, and enters enrolling mode.
- `process_frame()` builds a 640×480 NV12 `StImage` (`pixel_format = 2`, stride
  `640`) and calls `st_auth_enroll(&img, 0, &st_face_id)`.
- rc `0` or `201` records the 1-based face ID and returns finished; any other rc
  returns the mapped hint and continues.
- If enrollment completes and no authenticator ID exists yet, a random 63-bit
  ID is generated and saved.
- `enroll_end()` resets the engine, returns to idle, and yields the recorded
  face ID.

### Authentication in the engine

- `authenticate_start()` ensures initialization, refuses to start when no faces
  are enrolled, resets, sets orientation `8`, and enters authenticating mode.
- For each frame, the HAL checks the average Y luma (sampling every 16th byte).
  If `0 < avg_y < 55`, it applies a low-light boost before calling the engine:

  ```text
  gain  = clamp(88.0 / avg_y, 1.2, 3.2)
  luma  = clamp(pow(y / 255.0, 0.75) * gain * 255.0, 0, 255)
  ```

  Only the Y plane is transformed through a 256-entry LUT; the UV plane is
  copied unchanged, producing a temporary NV12 buffer. Otherwise the original
  frame is passed untouched.
- `st_auth_unlock(&img, 0, null, 0)` is called. rc `0` or `201` is a match; the
  matched face ID is read via `st_auth_get_last_unlock_id` and the operation
  finishes. Other codes return a hint; when `avg_y < 18` and rc is `1`, the hint
  is forced to `HINT_TOO_DARK`.
- Frame count, rc, `avg_y`, and whether the boost was applied are logged on the
  first frame and every 8th frame.
- `authenticate_end()` resets the engine and yields
  `(face_id, user_id, authenticator_id, op_id)` when a match was recorded.

### Low-light handling

Low-light tuning combines camera and engine behavior:

- Camera: AE target FPS range is narrowed to `[10, 30]` so the front camera can
  extend exposure in dark rooms; authentication requests use AE exposure
  compensation `+2`.
- Engine: authentication frames below average luma 55 get the gamma/LUT boost
  above, logged with `avg_y` and `boosted`.
- Hints: very dark frames (`avg_y < 18`) with no detection are reported as
  `TOO_DARK` to the UI.

### Engine state helpers

- `generate_challenge()` returns a random 63-bit value and stores it.
- `revoke_challenge()` clears it and echoes the argument.
- `remove_enrollments()` deletes per-face or all templates and clears the
  authenticator ID when nothing remains.
- `authenticator_id()` returns `0` with no faces; otherwise returns the stored
  ID, generating one on demand.
- `invalidate_authenticator_id()` generates a new ID (or `0` when no faces
  exist).
- `set_feature_bit()` / `get_features_mask()` persist bits for
  `REQUIRE_ATTENTION` (bit `0`) and `REQUIRE_DIVERSE_POSES` (bit `1`).

## Camera pipeline

Camera access is runtime-bound with `dlopen`/`dlsym`; there is no link-time
dependency on the vendor camera libraries.

Libraries searched, in order:

- `libcamera2ndk_vendor.so`, `/vendor/lib64/libcamera2ndk_vendor.so`,
  `libcamera2ndk.so`, `/system/lib64/libcamera2ndk.so`
- `libmediandk.so`, `/system/lib64/libmediandk.so`
- `libnativewindow.so`, `/system/lib64/libnativewindow.so`

Camera setup:

| Setting | Value |
| --- | --- |
| Camera selection | First camera reporting `LENS_FACING_FRONT` (ID cached) |
| Template | `TEMPLATE_PREVIEW` |
| Image size | `640x480` |
| Image format | `YUV_420_888` (`0x23`) |
| Reader capacity | `8` |
| Non-secure usage | `USAGE_CPU_READ_OFTEN` (`3`) |
| Secure usage | `USAGE_PROTECTED` (`0x4000`) |
| Request tag | `com.xiaomi.sessionparams.faceunlockMode` |
| Tag value | `1` with preview, `2` without preview |
| FPS range | `[10, 30]` |
| AE exposure compensation | `+2` when no preview (authentication) |

The HAL builds one capture session containing:

- an `AImageReader` output used for frame extraction;
- optionally, the framework preview output converted from the AIDL
  `NativeHandle`.

The preview conversion constructs a `native_handle_t`-compatible word array:

```text
version = 12
numFds  = number of file descriptors
numInts = number of integer words
fds[]   = duplicated file descriptors
ints[]  = original NativeHandle integer payload
```

The duplicated fds are closed when `PreviewSurface` is dropped, and the integer
payload is retained for spare-camera matching.

Frame extraction:

- Non-secure path: `YuvImage::from_image` validates the YUV420_888 plane layout,
  copies the Y plane row by row using row stride, and interleaves U/V into
  contiguous NV12 (`width * height * 3 / 2`). Enrollment releases the `AImage`
  immediately after copying; authentication processes the copy on the worker
  thread and deletes the image right after.
- Secure path (dormant because `is_secure_camera()` returns `false`):
  `AImage_getHardwareBuffer` → `AHardwareBuffer_getNativeHandle` → handle fd at
  index `3` → `unlock::process_frame_with_secure_fd`.

Camera open retries `build()` for up to 4 seconds with 150 ms sleeps when a
build step fails or another session is busy. Error codes returned to callers:
`1` for build/busy failures and `2` when `ACameraManager_openCamera` reports
`CAMERA_DISCONNECTED` (`-0x271a`). Device error/disconnect callbacks store the
error in a process-wide atomic and wake the frame condvar.

Teardown order (`Camera::shutdown`, also called from `Drop`): stop repeating
request, close capture session, free output targets, free preview targets, free
outputs, free preview outputs, delete image reader, free container, free
request, close camera device, delete camera manager. The camera busy flag is
cleared after teardown.

## TA / QSEECom module (retained, inactive)

`src/ta.rs` is compiled into the library but is no longer referenced by the active
HAL path. It preserves the reverse-engineered marble `mifaced@1.0` HIDL /
`libmiface.so` `seccammil` protocol for reference or future TEE integration:

- Dynamically loads `libQSEEComAPI.so` and `libdmabufheap.so`, resolving
  `QSEECom_start_app`, optional `QSEECom_start_app_V2`,
  `QSEECom_send_cmd`, optional `QSEECom_send_modified_cmd_64`, optional
  `QSEECom_set_bandwidth`, `QSEECom_shutdown_app`, and DMA-BUF heap allocation
  helpers.
- Selects TA `seccammi` on `ro.product.odm.device=cetus`, otherwise `seccammil`.
- TA firmware search paths: `/vendor/firmware_mnt/image`,
  `vendor/firmware_mnt/image`, `/firmware/image`, `/system/etc/firmware`, with
  optional in-memory `.mbn` loading via `QSEECom_start_app_V2`.
- Shared buffer layout: `0x440` request + `0x440` response = `0x880` total,
  preview buffer size `0x7d000`, ION address offset `0x408`, ION length offset
  `0x410`.
- Initialization handshake:
  - `keymaster64` (`sb_size 0x800`, request `0x40`, response `0x7c0`) command
    `0x205` parameter `0x10` to fetch the auth-token HMAC key (retried up to 5
    times);
  - `0x8011` to hand the HAT key to `seccammil`;
  - `0x8001` to load `/vendor/firmware_mnt/image/facemodel.bin` through a
    DMA-BUF ION buffer when the file exists;
  - `0x800e` to register a `0x7d000` preview buffer and keep it alive for the
    TA lifetime.
- DMA-BUF allocation tries heaps `qcom,qseecom`, `qcom,system`, then `system`.

Stock `marble` firmware does not ship `seccammil.mdt` or `facemodel.bin`; this is
why the active path uses the userspace SenseTime engine instead.

## Binder and AIDL binding

The Xiaomi interface sources are kept in
`aidl/vendor/xiaomi/hardware/seccam/`. The Rust AIDL bindings in
`src/gen/android` and `src/gen/vendor` are generated binder code, checked in
because the repository does not run an AIDL generator at build time. Android
framework AIDL types come from the platform interface definitions; only their
generated bindings are vendored here. `src/lib.rs` mounts each file with
`#[path = ...]` and re-exports the mangled names through `pub mod mangled`.

| Interface | Version | Hash |
| --- | --- | --- |
| `android.hardware.biometrics.face.IFace` | 3 | `fca1ab84dda6c013b251270d848eb6d964a6d765` |
| `android.hardware.biometrics.face.ISession` | 3 | `fca1ab84dda6c013b251270d848eb6d964a6d765` |
| `android.hardware.biometrics.face.ISessionCallback` | 3 | `fca1ab84dda6c013b251270d848eb6d964a6d765` |
| `vendor.xiaomi.hardware.seccam.IMiSecCam` | 1 | `a8daa897df4ec2807a6b097ce844910c7cd1a81c` |
| `vendor.xiaomi.hardware.seccam.IMiSecCamCallback` | 1 | `a8daa897df4ec2807a6b097ce844910c7cd1a81c` |

`declare_binder_interface!` emits the `Bn*` native and `Bp*` proxy types with
VINTF stability. `main.rs` creates `BnFace` and `BnMiSecCam` objects through
`new_binder` and registers them with `binder::add_service`.

### Vendored `binder_ndk_sys`

`vendor/binder_ndk_sys` is a patched copy of `binder_ndk_sys` 0.2.0. Its build
script:

1. Reads `src/symbols.txt`.
2. Generates a target-specific stub `libbinder_ndk` crate that exports those
   symbols.
3. Compiles the stub with the same Rust target.
4. Emits the link search path and `-lbinder_ndk`.
5. Runs `bindgen` over `src/BinderBindings.hpp` with the checked-in NDK and
   platform headers.

The stub exists to satisfy the linker for the target build; the device's Binder
NDK implementation provides the actual runtime symbols. The root `Cargo.toml`
uses both a path dependency and `[patch.crates-io]` so the transitive
`binder_ndk` dependency resolves to this vendored copy.

## `IMiSecCam` compatibility service

`src/seccam.rs` registers the Xiaomi secure-camera Binder endpoint expected by
vendor components. It implements the interface shape but not the secure-camera
pipeline:

| Method | Behavior |
| --- | --- |
| `getVersion(versionType)` | Returns `300` |
| `initSecCam(handle)` | Empty fd list → `-4` (`ERR_INVALID_HANDLE`); otherwise `-14` (`ERR_TA_UNAVAILABLE`) |
| `openSecCam(cameraId, callback)` | Stores callback, returns `-3` (`ERR_BUSY`) |
| `getSecImg(index, handle)` | Empty fd list → `-4`; otherwise `-14` |
| `closeSecCam()` | Clears callback, returns `0` |

The Face HAL uses the Camera2 non-secure path directly and does not depend on
this stub for enrollment or authentication. `IMiSecCam` is present so clients
that probe the vendor service do not fail service discovery.

## Building

Requirements:

- Rust with Edition 2024 support (Rust 1.85 or newer)
- Android NDK r28 (or a compatible NDK with API 32 clang wrappers)
- `libclang` for the vendored `bindgen` build
- `cargo` available in `PATH` while the build script compiles its stub
- `aarch64-linux-android` Rust target

`build.sh` is a convenience wrapper that expects the NDK at `/opt/android-ndk`
and links against API 32:

```bash
rustup target add aarch64-linux-android

./build.sh
```

Equivalent manual build with environment variables:

```sh
export NDK=/path/to/android-ndk-r28/toolchains/llvm/prebuilt/linux-x86_64

CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK/bin/aarch64-linux-android32-clang" \
BINDGEN_EXTRA_CLANG_ARGS_aarch64_linux_android="--target=aarch64-linux-android32 --sysroot=$NDK/sysroot -isystem $NDK/sysroot/usr/include/c++/v1" \
cargo build --release --target aarch64-linux-android
```

Alternatively, configure the linker once in the git-ignored
`.cargo/config.toml`:

```toml
[target.aarch64-linux-android]
linker = "/path/to/android-ndk-r28/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android32-clang"
```

The release profile uses `opt-level = 3`, thin LTO, a single codegen unit,
`panic = "abort"`, and stripping.

Outputs:

```text
target/aarch64-linux-android/release/mifaced
target/aarch64-linux-android/release/ext_cmd
target/aarch64-linux-android/release/test_client
```

`mifaced` is the HAL service. The two auxiliary binaries are optional diagnostic
tools and are not required at runtime. Binaries are linked against Android NDK
API 32.

## Deployment

The stock firmware keeps the vendor HAL at `/odm/bin/hw/mifaced` on a read-only
partition. A non-persistent deployment bind-mounts the new binary over it:

```sh
adb push target/aarch64-linux-android/release/mifaced /data/local/tmp/mifaced-rust
adb shell su -c 'chmod 755 /data/local/tmp/mifaced-rust'
adb shell su -c 'chcon u:object_r:hal_miface_default_exec:s0 /data/local/tmp/mifaced-rust'
adb shell su -c 'stop vendor.miface'
adb shell su -c 'umount /odm/bin/hw/mifaced 2>/dev/null'
adb shell su -c 'mount --bind /data/local/tmp/mifaced-rust /odm/bin/hw/mifaced'
adb shell su -c 'start vendor.miface'
```

The existing init service is `vendor.miface`. The binary must run with the
SELinux label and process context expected by that service. The bind mount and
the process state are lost on reboot.

The device must already provide:

- `libstfaceunlockocl.so` with a compatible SenseTime FaceAuth ABI, plus the
  matching engine license behavior (the license blob is embedded in the binary);
- the vendor Camera2 NDK provider and media/nativewindow libraries;
- a writable face data directory under `/data/vendor_de/<user>/facedata` (or
  `/data/vendor/facedata/user_<user>`) with the SELinux permissions expected by
  the face HAL domain;
- permission for the face HAL domain to access the camera and vendor data;
- the stock face HAL init service and its dependency ordering.

No engine `.so`, camera library, TA image, or firmware file is installed by
this repository.

## Diagnostics

Logcat tag: `oplus-miface` (message prefix `hoshikv | `).

```sh
adb logcat -s oplus-miface
```

Useful log lines include `loaded SenseTime HyperOS face engine: <path>`,
`st_face_init_license rc=...`, `st_auth_init dir=... rc=... ver=...`,
`SenseTime HyperOS face engine ready=... user=... faces=...`, `camera opened
secure=... preview=...`, `enroll info=<raw> -> help=<mapped>`, and
`SenseTime auth frame=... rc=... avg_y=... boosted=...`.

`ext_cmd` initializes the engine, sets active user `8/0`, generates and revokes
a challenge, and prints features, enrollment count, and authenticator ID:

```sh
adb push target/aarch64-linux-android/release/ext_cmd /data/local/tmp/
adb shell su -c /data/local/tmp/ext_cmd
```

`test_client` connects to `IFace/default`, reads sensor properties, creates a
session for sensor `8` / user `0`, requests enrollment enumeration, and closes
the session. It logs all `ISessionCallback` events:

```sh
adb push target/aarch64-linux-android/release/test_client /data/local/tmp/
adb shell su -c /data/local/tmp/test_client
```

If `/data/local/tmp/camtest` exists, `mifaced` opens a secure camera once during
startup and logs the result before registering Binder services. This is a
bring-up hook; remove the marker to disable it.

## Design constraints and limitations

- The implementation is specific to `marble` firmware and the HyperOS SenseTime
  engine ABI (`libstfaceunlockocl.so`).
- Sensor ID `8`, preview geometry, feature limits, and camera selection are
  fixed in source.
- The first front-facing camera is selected; there is no multi-camera or
  external-camera support.
- Capture is fixed at `640x480` YUV420 with an eight-image reader.
- Secure camera is disabled: `is_secure_camera()` returns `false` and
  `persist.vendor.security.securecamera` is forced to `false`. Frames are
  processed in userspace as non-secure NV12.
- Face templates are stored by the vendor engine under
  `/data/vendor_de/<user_id>/facedata` (fallback
  `/data/vendor/facedata/user_<user_id>`); they are not stored in a TEE.
- The `HardwareAuthToken` is constructed in userspace with a zeroed 32-byte MAC,
  `authenticatorType = NONE`, and a challenge of `0`; it is not backed by a
  Keymaster-signed HAT.
- Lockout is not enforced by this HAL: `authenticate_start` never reports
  timed/permanent lockout, `resetLockout` always succeeds, and HAT arguments to
  `enroll`, `setFeature`, and `resetLockout` are ignored.
- `generateChallenge` produces a random challenge that is not validated during
  authentication.
- `getEnrollmentConfig` returns no stage configuration.
- `detectInteraction` is unsupported.
- Enrollment progress pacing (`4 → 3 → 2 → 1` at 320 ms, 350 ms schedule
  beforehand) and the 2500 ms post-enroll preview hold are tuned to ColorOS
  enrollment UI behavior and override SenseTime's natural enroll timing.
- Low-light handling is heuristic: AE FPS `[10, 30]`, EV `+2` without preview,
  gamma/LUT luma boost when `avg_y < 55`, and a `TOO_DARK` hint when
  `avg_y < 18`.
- Engine calls are serialized process-wide; camera access is process-global
  serialized with one spare parked camera reused for quick retries.
- Fixed timeouts: 60 seconds for enrollment, 5 seconds for authentication.
- `IMiSecCam` is a service-discovery stub, not a functioning secure-camera
  implementation.
- `src/ta.rs` is retained but inactive; the `seccammil`/`keymaster64` QSEECom
  path is not exercised by the active HAL.
- The checked-in AIDL bindings are fixed to the version/hash values listed
  above; changing them requires regenerating the binding files.
- Proprietary engine behavior (template format, matching thresholds, liveness
  checks, status codes) is not visible in this repository and is trusted as-is.

## Security model

Trust boundaries:

- **Framework to HAL**: Binder AIDL. The HAL validates command framing and
  state transitions, but does not authenticate the caller beyond normal Binder
  service policy.
- **HAL to SenseTime engine**: in-process vendor library (`dlopen`). The engine
  receives raw 640×480 NV12 frames and owns templates, matching, liveness, and
  license validation.
- **HAL to storage**: the HAL writes only `st_meta.bin` (authenticator ID and
  feature mask); face templates are managed by the vendor engine in the same
  directory.
- **HAL to framework**: authentication success reports a synthesized
  `HardwareAuthToken` with an all-zero MAC rather than a TEE/Keymaster-signed
  token.

The HAL does not itself store biometric templates or cryptographic keys beyond
the engine metadata. It runs as the vendor face HAL and therefore requires the
platform's normal SELinux and Binder permissions for camera and vendor data
access.

## License and credits

No license file is currently included for this project. Add an explicit license
before redistributing it.

`src/st_license.txt` is the SenseTime FaceAuth license blob from the target
device firmware. Per its header, it remains the property of SenseTime and may
not be disclosed or published to unlicensed third parties; review those terms
before publishing this repository or its binaries.

The vendored `binder_ndk_sys` crate is Apache-2.0, and the checked-in AIDL
bindings derive from Android interface definitions.

Lineage: the OPlus enrollment policy and preview-surface parking layer came from
`oplus-mifaced-rs`; the originally reverse-engineered `seccammil` `0x80xx`
QSEECom protocol came from `miface-hidl-rs` / marble's `libmiface.so`.
Recognition is now performed by the HyperOS SenseTime OpenCL GPU engine.
