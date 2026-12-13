#![forbid(unsafe_code)]
#[derive(Debug)]
pub struct r#EnrollmentFrame {
  pub r#cell: Option<crate::mangled::_7_android_8_hardware_10_biometrics_4_face_4_Cell>,
  pub r#stage: crate::mangled::_7_android_8_hardware_10_biometrics_4_face_15_EnrollmentStage,
  pub r#data: crate::mangled::_7_android_8_hardware_10_biometrics_4_face_9_BaseFrame,
}
impl Default for r#EnrollmentFrame {
  fn default() -> Self {
    Self {
      r#cell: Default::default(),
      r#stage: crate::mangled::_7_android_8_hardware_10_biometrics_4_face_15_EnrollmentStage::UNKNOWN,
      r#data: Default::default(),
    }
  }
}
impl binder::Parcelable for r#EnrollmentFrame {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> std::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#cell)?;
      subparcel.write(&self.r#stage)?;
      subparcel.write(&self.r#data)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> std::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#cell = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#stage = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#data = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#EnrollmentFrame);
binder::impl_deserialize_for_parcelable!(r#EnrollmentFrame);
impl binder::binder_impl::ParcelableMetadata for r#EnrollmentFrame {
  fn get_descriptor() -> &'static str { "android.hardware.biometrics.face.EnrollmentFrame" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#EnrollmentFrame as _7_android_8_hardware_10_biometrics_4_face_15_EnrollmentFrame;
}
