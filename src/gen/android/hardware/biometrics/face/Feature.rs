#![forbid(unsafe_code)]
#![allow(non_upper_case_globals)]
use binder::declare_binder_enum;
declare_binder_enum! {
  r#Feature : [i8; 3] {
    r#REQUIRE_ATTENTION = 0,
    r#REQUIRE_DIVERSE_POSES = 1,
    r#DEBUG = 2,
  }
}
pub(crate) mod mangled {
 pub use super::r#Feature as _7_android_8_hardware_10_biometrics_4_face_7_Feature;
}
