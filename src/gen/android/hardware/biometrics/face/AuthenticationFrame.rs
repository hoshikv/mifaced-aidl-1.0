#![forbid(unsafe_code)]
#[derive(Debug)]
pub struct r#AuthenticationFrame {
  pub r#data: crate::mangled::_7_android_8_hardware_10_biometrics_4_face_9_BaseFrame,
}
impl Default for r#AuthenticationFrame {
  fn default() -> Self {
    Self {
      r#data: Default::default(),
    }
  }
}
impl binder::Parcelable for r#AuthenticationFrame {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> std::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#data)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> std::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#data = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#AuthenticationFrame);
binder::impl_deserialize_for_parcelable!(r#AuthenticationFrame);
impl binder::binder_impl::ParcelableMetadata for r#AuthenticationFrame {
  fn get_descriptor() -> &'static str { "android.hardware.biometrics.face.AuthenticationFrame" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#AuthenticationFrame as _7_android_8_hardware_10_biometrics_4_face_19_AuthenticationFrame;
}
