#![forbid(unsafe_code)]
#![allow(non_upper_case_globals)]
use binder::declare_binder_enum;
declare_binder_enum! {
  r#EnrollmentType : [i8; 2] {
    r#DEFAULT = 0,
    r#ACCESSIBILITY = 1,
  }
}
pub(crate) mod mangled {
 pub use super::r#EnrollmentType as _7_android_8_hardware_10_biometrics_4_face_14_EnrollmentType;
}
