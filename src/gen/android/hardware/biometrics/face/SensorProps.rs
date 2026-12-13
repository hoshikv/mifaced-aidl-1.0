#![forbid(unsafe_code)]
#[derive(Debug)]
pub struct r#SensorProps {
  pub r#commonProps: crate::mangled::_7_android_8_hardware_10_biometrics_6_common_11_CommonProps,
  pub r#sensorType: crate::mangled::_7_android_8_hardware_10_biometrics_4_face_14_FaceSensorType,
  pub r#halControlsPreview: bool,
  pub r#previewDisplayId: i32,
  pub r#enrollPreviewWidth: i32,
  pub r#enrollPreviewHeight: i32,
  pub r#enrollTranslationX: f32,
  pub r#enrollTranslationY: f32,
  pub r#enrollPreviewScale: f32,
  pub r#supportsDetectInteraction: bool,
}
impl Default for r#SensorProps {
  fn default() -> Self {
    Self {
      r#commonProps: Default::default(),
      r#sensorType: crate::mangled::_7_android_8_hardware_10_biometrics_4_face_14_FaceSensorType::UNKNOWN,
      r#halControlsPreview: false,
      r#previewDisplayId: 0,
      r#enrollPreviewWidth: 0,
      r#enrollPreviewHeight: 0,
      r#enrollTranslationX: 0.000000f32,
      r#enrollTranslationY: 0.000000f32,
      r#enrollPreviewScale: 0.000000f32,
      r#supportsDetectInteraction: false,
    }
  }
}
impl binder::Parcelable for r#SensorProps {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> std::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#commonProps)?;
      subparcel.write(&self.r#sensorType)?;
      subparcel.write(&self.r#halControlsPreview)?;
      subparcel.write(&self.r#previewDisplayId)?;
      subparcel.write(&self.r#enrollPreviewWidth)?;
      subparcel.write(&self.r#enrollPreviewHeight)?;
      subparcel.write(&self.r#enrollTranslationX)?;
      subparcel.write(&self.r#enrollTranslationY)?;
      subparcel.write(&self.r#enrollPreviewScale)?;
      subparcel.write(&self.r#supportsDetectInteraction)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> std::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#commonProps = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#sensorType = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#halControlsPreview = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#previewDisplayId = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#enrollPreviewWidth = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#enrollPreviewHeight = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#enrollTranslationX = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#enrollTranslationY = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#enrollPreviewScale = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#supportsDetectInteraction = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#SensorProps);
binder::impl_deserialize_for_parcelable!(r#SensorProps);
impl binder::binder_impl::ParcelableMetadata for r#SensorProps {
  fn get_descriptor() -> &'static str { "android.hardware.biometrics.face.SensorProps" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#SensorProps as _7_android_8_hardware_10_biometrics_4_face_11_SensorProps;
}
