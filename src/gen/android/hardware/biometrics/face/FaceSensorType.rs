#![forbid(unsafe_code)]
#![allow(non_upper_case_globals)]
use binder::declare_binder_enum;
declare_binder_enum! {
  r#FaceSensorType : [i8; 3] {
    r#UNKNOWN = 0,
    r#RGB = 1,
    r#IR = 2,
  }
}
pub(crate) mod mangled {
 pub use super::r#FaceSensorType as _7_android_8_hardware_10_biometrics_4_face_14_FaceSensorType;
}
