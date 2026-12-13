#![forbid(unsafe_code)]
#[derive(Debug)]
pub struct r#Cell {
  pub r#x: i32,
  pub r#y: i32,
  pub r#z: i32,
}
impl Default for r#Cell {
  fn default() -> Self {
    Self {
      r#x: 0,
      r#y: 0,
      r#z: 0,
    }
  }
}
impl binder::Parcelable for r#Cell {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> std::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#x)?;
      subparcel.write(&self.r#y)?;
      subparcel.write(&self.r#z)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> std::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#x = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#y = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#z = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#Cell);
binder::impl_deserialize_for_parcelable!(r#Cell);
impl binder::binder_impl::ParcelableMetadata for r#Cell {
  fn get_descriptor() -> &'static str { "android.hardware.biometrics.face.Cell" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#Cell as _7_android_8_hardware_10_biometrics_4_face_4_Cell;
}
