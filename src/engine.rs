use crate::{logi, logw};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const WIDTH: usize = 640;
const HEIGHT: usize = 480;
const DESC_LEN: usize = 256;
const ENROLL_SAMPLES: usize = 5;
const ENROLL_MIN_INTERVAL_MS: u128 = 320;
const AUTH_MATCH_THRESHOLD: f32 = 0.54;
const AUTH_CONFIRM_FRAMES: u32 = 1;

const MAGIC: &[u8; 8] = b"MIFACE2D";
const STORAGE_VERSION: u32 = 1;

// Android Face AcquiredInfo codes understood by ColorOS UI
pub const HINT_GOOD: u32 = 0;
pub const HINT_TOO_BRIGHT: u32 = 2;
pub const HINT_TOO_DARK: u32 = 3;
pub const HINT_TOO_CLOSE: u32 = 4;
pub const HINT_TOO_FAR: u32 = 5;
pub const HINT_NOT_DETECTED: u32 = 11;
pub const HINT_BLURRY: u32 = 12;

#[derive(Clone)]
struct FaceTemplate {
    id: i32,
    samples: Vec<[f32; DESC_LEN]>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveMode {
    Idle,
    Enrolling,
    Authenticating,
}

struct EngineState {
    user_id: i32,
    storage_dir: PathBuf,
    authenticator_id: i64,
    next_face_id: i32,
    features_mask: u32,
    templates: Vec<FaceTemplate>,
    active_challenge: i64,
    mode: ActiveMode,
    enroll_samples: Vec<[f32; DESC_LEN]>,
    last_sample_at: Option<Instant>,
    enrolled_face_id: Option<i32>,
    auth_op_id: u64,
    auth_matched_id: Option<i32>,
    auth_confirm_count: u32,
    auth_last_candidate: i32,
}

impl Default for EngineState {
    fn default() -> Self {
        Self {
            user_id: 0,
            storage_dir: PathBuf::from("/data/vendor/facedata"),
            authenticator_id: 0,
            next_face_id: 1,
            features_mask: 0,
            templates: Vec::new(),
            active_challenge: 0,
            mode: ActiveMode::Idle,
            enroll_samples: Vec::new(),
            last_sample_at: None,
            enrolled_face_id: None,
            auth_op_id: 0,
            auth_matched_id: None,
            auth_confirm_count: 0,
            auth_last_candidate: 0,
        }
    }
}

static ENGINE: Mutex<Option<EngineState>> = Mutex::new(None);

fn with_engine<R>(f: impl FnOnce(&mut EngineState) -> R) -> R {
    let mut guard = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
    let state = guard.get_or_insert_with(|| {
        let mut s = EngineState::default();
        s.storage_dir = resolve_storage_dir(0);
        s.load_from_disk();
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

impl EngineState {
    fn db_path(&self) -> PathBuf {
        self.storage_dir.join("templates.bin")
    }

    fn load_from_disk(&mut self) {
        self.templates.clear();
        let path = self.db_path();
        let Ok(bytes) = fs::read(&path) else {
            return;
        };
        if bytes.len() < 28 || &bytes[0..8] != MAGIC {
            return;
        }
        let ver = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
        if ver != STORAGE_VERSION {
            return;
        }
        self.authenticator_id = i64::from_le_bytes(bytes[12..20].try_into().unwrap());
        self.next_face_id = i32::from_le_bytes(bytes[20..24].try_into().unwrap()).max(1);
        self.features_mask = u32::from_le_bytes(bytes[24..28].try_into().unwrap());
        if bytes.len() < 32 {
            return;
        }
        let count = u32::from_le_bytes(bytes[28..32].try_into().unwrap()) as usize;
        let mut pos = 32usize;
        for _ in 0..count.min(16) {
            if pos + 8 > bytes.len() {
                break;
            }
            let id = i32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap());
            let sample_count = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
            pos += 8;
            let mut samples = Vec::with_capacity(sample_count.min(16));
            for _ in 0..sample_count.min(16) {
                if pos + DESC_LEN * 4 > bytes.len() {
                    break;
                }
                let mut desc = [0f32; DESC_LEN];
                for i in 0..DESC_LEN {
                    desc[i] = f32::from_le_bytes(
                        bytes[pos + i * 4..pos + i * 4 + 4].try_into().unwrap(),
                    );
                }
                pos += DESC_LEN * 4;
                samples.push(desc);
            }
            if !samples.is_empty() {
                self.templates.push(FaceTemplate { id, samples });
            }
        }
        logi!(
            "engine loaded user={} faces={} auth_id={:#x}",
            self.user_id,
            self.templates.len(),
            self.authenticator_id
        );
    }

    fn save_to_disk(&self) {
        let _ = fs::create_dir_all(&self.storage_dir);
        let mut out = Vec::with_capacity(4096);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&STORAGE_VERSION.to_le_bytes());
        out.extend_from_slice(&self.authenticator_id.to_le_bytes());
        out.extend_from_slice(&self.next_face_id.to_le_bytes());
        out.extend_from_slice(&self.features_mask.to_le_bytes());
        out.extend_from_slice(&(self.templates.len() as u32).to_le_bytes());
        for tpl in &self.templates {
            out.extend_from_slice(&tpl.id.to_le_bytes());
            out.extend_from_slice(&(tpl.samples.len() as u32).to_le_bytes());
            for desc in &tpl.samples {
                for &v in desc {
                    out.extend_from_slice(&v.to_le_bytes());
                }
            }
        }
        let tmp = self.storage_dir.join("templates.bin.tmp");
        let dst = self.db_path();
        if fs::write(&tmp, &out).is_ok() {
            let _ = fs::rename(&tmp, &dst);
        } else if let Err(e) = fs::write(&dst, &out) {
            logw!("engine save failed path={}: {e}", Path::display(&dst));
        }
    }
}

/// Detects the face bounding box & centroid in a 640x480 NV12 frame.
fn detect_face_roi(nv12: &[u8]) -> Result<(usize, usize, usize), u32> {
    let y_size = WIDTH * HEIGHT;
    let uv_size = y_size / 2;
    if nv12.len() < y_size + uv_size {
        return Err(HINT_NOT_DETECTED);
    }
    let y_plane = &nv12[..y_size];
    let uv_plane = &nv12[y_size..y_size + uv_size];

    // Scan central 60% portrait region (stride 4 for speed)
    let x0 = WIDTH / 5;
    let x1 = WIDTH - x0;
    let y0 = HEIGHT / 6;
    let y1 = HEIGHT - y0;

    let mut luma_sum = 0u64;
    let mut total_pts = 0u64;
    let mut skin_pts = 0u64;
    let mut skin_x_sum = 0u64;
    let mut skin_y_sum = 0u64;
    let mut min_sx = WIDTH;
    let mut max_sx = 0usize;
    let mut min_sy = HEIGHT;
    let mut max_sy = 0usize;

    let mut row = y0;
    while row < y1 {
        let uv_row = (row >> 1) * WIDTH;
        let y_row = row * WIDTH;
        let mut col = x0;
        while col < x1 {
            let yv = y_plane[y_row + col] as u64;
            luma_sum += yv;
            total_pts += 1;

            let uv_idx = uv_row + (col & !1);
            let cb = uv_plane[uv_idx];
            let cr = uv_plane[uv_idx + 1];
            // YCbCr skin cluster (tolerant across lighting conditions)
            if yv > 24 && (70..=135).contains(&cb) && (126..=182).contains(&cr) {
                skin_pts += 1;
                skin_x_sum += col as u64;
                skin_y_sum += row as u64;
                if col < min_sx {
                    min_sx = col;
                }
                if col > max_sx {
                    max_sx = col;
                }
                if row < min_sy {
                    min_sy = row;
                }
                if row > max_sy {
                    max_sy = row;
                }
            }
            col += 4;
        }
        row += 4;
    }

    if total_pts == 0 {
        return Err(HINT_NOT_DETECTED);
    }
    let mean_luma = luma_sum / total_pts;
    if mean_luma < 14 {
        return Err(HINT_TOO_DARK);
    }
    if mean_luma > 246 {
        return Err(HINT_TOO_BRIGHT);
    }

    let skin_ratio = (skin_pts as f32) / (total_pts as f32);
    if skin_ratio < 0.05 {
        return Err(HINT_NOT_DETECTED);
    }
    if skin_ratio > 0.94 {
        return Err(HINT_TOO_CLOSE);
    }

    let box_w = max_sx.saturating_sub(min_sx);
    let box_h = max_sy.saturating_sub(min_sy);
    if box_w < 64 || box_h < 64 {
        return Err(HINT_TOO_FAR);
    }

    let cx = (skin_x_sum / skin_pts) as usize;
    let cy = (skin_y_sum / skin_pts) as usize;
    let half = ((box_w.max(box_h) * 5) / 8).clamp(80, 190);
    Ok((cx, cy, half))
}

/// Extracts a 256-dim L2-normalized spatial HOG + local contrast descriptor
/// from a centered crop `(cx, cy, half)` in the Y plane.
fn extract_descriptor_at(y_plane: &[u8], cx: usize, cy: usize, half: usize) -> Result<[f32; DESC_LEN], u32> {
    let half = half.clamp(70, 210);
    let rx0 = cx.saturating_sub(half).min(WIDTH - 140);
    let ry0 = cy.saturating_sub(half).min(HEIGHT - 140);
    let rx1 = (rx0 + half * 2).min(WIDTH);
    let ry1 = (ry0 + half * 2).min(HEIGHT);
    let rw = rx1 - rx0;
    let rh = ry1 - ry0;

    // Resample ROI to 64x64 grayscale patch
    const PATCH: usize = 64;
    let mut patch = [0f32; PATCH * PATCH];
    let mut p_sum = 0f32;
    for py in 0..PATCH {
        let sy = ry0 + (py * rh) / PATCH;
        let y_row = sy * WIDTH;
        for px in 0..PATCH {
            let sx = rx0 + (px * rw) / PATCH;
            let val = y_plane[y_row + sx] as f32;
            patch[py * PATCH + px] = val;
            p_sum += val;
        }
    }
    let p_mean = p_sum / (PATCH * PATCH) as f32;
    let mut var = 0f32;
    for &v in &patch {
        let d = v - p_mean;
        var += d * d;
    }
    let std = (var / (PATCH * PATCH) as f32).sqrt();
    if std < 10.0 {
        return Err(HINT_BLURRY);
    }
    // Zero-mean, unit-variance illumination normalization
    for v in &mut patch {
        *v = (*v - p_mean) / std;
    }

    // Compute sharpness (edge energy) & 256-dim spatial HOG + cell intensity/contrast descriptor:
    // - 4x4 spatial cells (16 cells) x 8 gradient orientation bins = 128 dims
    // - 8x8 spatial cells (64 cells) x 2 (mean, std) = 128 dims
    let mut desc = [0f32; DESC_LEN];
    let mut edge_energy = 0f32;

    // 1. 4x4 cells x 8-bin HOG (dims 0..128)
    for y in 1..(PATCH - 1) {
        let cy_cell = (y * 4) / PATCH;
        for x in 1..(PATCH - 1) {
            let cx_cell = (x * 4) / PATCH;
            let gx = patch[y * PATCH + (x + 1)] - patch[y * PATCH + (x - 1)];
            let gy = patch[(y + 1) * PATCH + x] - patch[(y - 1) * PATCH + x];
            let mag = (gx * gx + gy * gy).sqrt();
            edge_energy += mag;
            let angle = gy.atan2(gx); // -pi..pi
            let norm = (angle + std::f32::consts::PI) / (2.0 * std::f32::consts::PI);
            let bin = ((norm * 8.0) as usize).min(7);
            desc[(cy_cell * 4 + cx_cell) * 8 + bin] += mag;
        }
    }
    let avg_edge = edge_energy / ((PATCH - 2) * (PATCH - 2)) as f32;
    if avg_edge < 0.08 {
        return Err(HINT_BLURRY);
    }

    // 2. 8x8 cells x (mean, std) (dims 128..256)
    for cy_cell in 0..8 {
        for cx_cell in 0..8 {
            let mut s = 0f32;
            for dy in 0..8 {
                let py = cy_cell * 8 + dy;
                for dx in 0..8 {
                    let px = cx_cell * 8 + dx;
                    s += patch[py * PATCH + px];
                }
            }
            let m = s / 64.0;
            let mut v = 0f32;
            for dy in 0..8 {
                let py = cy_cell * 8 + dy;
                for dx in 0..8 {
                    let px = cx_cell * 8 + dx;
                    let d = patch[py * PATCH + px] - m;
                    v += d * d;
                }
            }
            let base = 128 + (cy_cell * 8 + cx_cell) * 2;
            desc[base] = m;
            desc[base + 1] = (v / 64.0).sqrt();
        }
    }

    // L2 normalize both halves equally so HOG and spatial appearance carry balanced weight
    normalize_slice(&mut desc[..128]);
    normalize_slice(&mut desc[128..]);
    normalize_slice(&mut desc);
    Ok(desc)
}

fn normalize_slice(v: &mut [f32]) {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 1e-6 {
        for x in v.iter_mut() {
            *x /= norm;
        }
    }
}

fn cosine_sim(a: &[f32; DESC_LEN], b: &[f32; DESC_LEN]) -> f32 {
    let mut dot = 0f32;
    for i in 0..DESC_LEN {
        dot += a[i] * b[i];
    }
    dot
}

pub fn init() -> bool {
    with_engine(|s| {
        logi!(
            "built-in 2D face engine ready user={} faces={}",
            s.user_id,
            s.templates.len()
        );
    });
    true
}

pub fn set_active_user(user_id: i32) -> bool {
    with_engine(|s| {
        s.user_id = user_id;
        s.storage_dir = resolve_storage_dir(user_id);
        s.load_from_disk();
    });
    true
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
    with_engine(|s| s.templates.iter().map(|t| t.id).collect())
}

pub fn enrolled_count() -> i32 {
    with_engine(|s| s.templates.len() as i32)
}

pub fn remove_enrollments(ids: &[i32]) -> bool {
    with_engine(|s| {
        if ids.is_empty() {
            return true;
        }
        s.templates.retain(|t| !ids.contains(&t.id));
        if s.templates.is_empty() {
            s.authenticator_id = 0;
        }
        s.save_to_disk();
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
        s.save_to_disk();
        true
    })
}

pub fn authenticator_id() -> i64 {
    with_engine(|s| {
        if s.templates.is_empty() {
            0
        } else {
            s.authenticator_id
        }
    })
}

pub fn invalidate_authenticator_id() -> i64 {
    with_engine(|s| {
        if s.templates.is_empty() {
            s.authenticator_id = 0;
        } else {
            s.authenticator_id = (random_u64() & 0x7fff_ffff_ffff_ffff) as i64;
            s.save_to_disk();
        }
        s.authenticator_id
    })
}

pub fn enroll_start() -> bool {
    with_engine(|s| {
        s.mode = ActiveMode::Enrolling;
        s.enroll_samples.clear();
        s.last_sample_at = None;
        s.enrolled_face_id = None;
        logi!("engine enroll_start");
        true
    })
}

pub fn enroll_end() -> Option<i32> {
    with_engine(|s| {
        s.mode = ActiveMode::Idle;
        let id = s.enrolled_face_id.take();
        s.enroll_samples.clear();
        id
    })
}

pub fn authenticate_start(op_id: u64) -> bool {
    with_engine(|s| {
        if s.templates.is_empty() {
            logw!("engine authenticate_start: no enrolled faces");
            return false;
        }
        s.mode = ActiveMode::Authenticating;
        s.auth_op_id = op_id;
        s.auth_matched_id = None;
        s.auth_confirm_count = 0;
        s.auth_last_candidate = 0;
        logi!("engine authenticate_start op_id={op_id}");
        true
    })
}

pub fn authenticate_end() -> Option<(i32, i64, i64, u64)> {
    with_engine(|s| {
        s.mode = ActiveMode::Idle;
        let id = s.auth_matched_id.take()?;
        Some((id, s.user_id as i64, s.authenticator_id, s.auth_op_id))
    })
}

/// Processes a non-secure 640x480 NV12 frame.
/// Returns `(finished: bool, hint_code: u32)`.
pub fn process_frame(nv12: &[u8]) -> (bool, u32) {
    let (cx, cy, half) = match detect_face_roi(nv12) {
        Ok(roi) => roi,
        Err(hint) => return (false, hint),
    };
    let y_plane = &nv12[..(WIDTH * HEIGHT)];

    let mode = with_engine(|s| s.mode);
    match mode {
        ActiveMode::Enrolling => {
            let desc = match extract_descriptor_at(y_plane, cx, cy, half) {
                Ok(d) => d,
                Err(hint) => return (false, hint),
            };
            with_engine(|s| {
                if s.mode != ActiveMode::Enrolling {
                    return (false, HINT_NOT_DETECTED);
                }
                let now = Instant::now();
                if let Some(prev) = s.last_sample_at {
                    if now.duration_since(prev).as_millis() < ENROLL_MIN_INTERVAL_MS {
                        return (false, HINT_GOOD);
                    }
                }
                s.enroll_samples.push(desc);
                s.last_sample_at = Some(now);
                logi!(
                    "engine enroll sample {}/{}",
                    s.enroll_samples.len(),
                    ENROLL_SAMPLES
                );
                if s.enroll_samples.len() >= ENROLL_SAMPLES {
                    let face_id = s.next_face_id;
                    s.next_face_id += 1;
                    if s.authenticator_id == 0 {
                        s.authenticator_id = (random_u64() & 0x7fff_ffff_ffff_ffff) as i64;
                    }
                    let samples = std::mem::take(&mut s.enroll_samples);
                    s.templates.push(FaceTemplate { id: face_id, samples });
                    s.enrolled_face_id = Some(face_id);
                    s.save_to_disk();
                    logi!("engine enroll complete face_id={face_id}");
                    (true, HINT_GOOD)
                } else {
                    (false, HINT_GOOD)
                }
            })
        }
        ActiveMode::Authenticating => {
            // Multi-scale & multi-offset matching (~1.5ms total) so slight head
            // tilt, viewing angle, or distance shifts match on the first frame.
            let shift = (half / 8).max(12);
            let candidates = [
                (cx, cy, half),
                (cx, cy, (half * 85) / 100),
                (cx, cy, (half * 118) / 100),
                (cx, cy.saturating_sub(shift), half),
                (cx, (cy + shift).min(HEIGHT - 1), half),
            ];
            let mut descs = Vec::with_capacity(candidates.len());
            let mut last_err = HINT_BLURRY;
            for &(ccx, ccy, chalf) in &candidates {
                match extract_descriptor_at(y_plane, ccx, ccy, chalf) {
                    Ok(d) => descs.push(d),
                    Err(e) => last_err = e,
                }
            }
            if descs.is_empty() {
                return (false, last_err);
            }
            with_engine(|s| {
                if s.mode != ActiveMode::Authenticating {
                    return (false, HINT_NOT_DETECTED);
                }
                let mut best_id = 0i32;
                let mut best_score = 0f32;
                for desc in &descs {
                    for tpl in &s.templates {
                        for sample in &tpl.samples {
                            let sim = cosine_sim(desc, sample);
                            if sim > best_score {
                                best_score = sim;
                                best_id = tpl.id;
                            }
                        }
                    }
                }
                if best_id != 0 && best_score >= AUTH_MATCH_THRESHOLD {
                    if s.auth_last_candidate == best_id {
                        s.auth_confirm_count += 1;
                    } else {
                        s.auth_last_candidate = best_id;
                        s.auth_confirm_count = 1;
                    }
                    if s.auth_confirm_count >= AUTH_CONFIRM_FRAMES {
                        s.auth_matched_id = Some(best_id);
                        logi!("engine auth matched face_id={best_id} score={best_score:.3}");
                        return (true, HINT_GOOD);
                    }
                    (false, HINT_GOOD)
                } else {
                    s.auth_confirm_count = 0;
                    (false, HINT_NOT_DETECTED)
                }
            })
        }
        ActiveMode::Idle => (false, HINT_NOT_DETECTED),
    }
}
