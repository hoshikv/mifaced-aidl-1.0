#![forbid(unsafe_code)]
#![allow(non_upper_case_globals)]
use binder::declare_binder_enum;
declare_binder_enum! {
  r#Error : [i8; 9] {
    r#UNKNOWN = 0,
    r#HW_UNAVAILABLE = 1,
    r#UNABLE_TO_PROCESS = 2,
    r#TIMEOUT = 3,
    r#NO_SPACE = 4,
    r#CANCELED = 5,
    r#UNABLE_TO_REMOVE = 6,
    r#VENDOR = 7,
    r#REENROLL_REQUIRED = 8,
  }
}
pub(crate) mod mangled {
 pub use super::r#Error as _7_android_8_hardware_10_biometrics_4_face_5_Error;
}
