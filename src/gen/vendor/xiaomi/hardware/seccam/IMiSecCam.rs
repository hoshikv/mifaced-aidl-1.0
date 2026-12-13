#![forbid(unsafe_code)]
#![allow(non_upper_case_globals)]
#![allow(non_snake_case)]
#[allow(unused_imports)] use binder::binder_impl::IBinderInternal;
use binder::declare_binder_interface;
declare_binder_interface! {
  IMiSecCam["vendor.xiaomi.hardware.seccam.IMiSecCam"] {
    native: BnMiSecCam(on_transact),
    proxy: BpMiSecCam {
      cached_version: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1),
      cached_hash: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None)
    },
    async: IMiSecCamAsync,
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IMiSecCam: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "vendor.xiaomi.hardware.seccam.IMiSecCam" }
  fn r#getVersion(&self, _arg_versionType: i32) -> binder::Result<i32>;
  fn r#initSecCam(&self, _arg_handle: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<i32>;
  fn r#openSecCam(&self, _arg_cameraId: i32, _arg_callback: &binder::Strong<dyn crate::mangled::_6_vendor_6_xiaomi_8_hardware_6_seccam_17_IMiSecCamCallback>) -> binder::Result<i32>;
  fn r#getSecImg(&self, _arg_index: i32, _arg_image: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<i32>;
  fn r#closeSecCam(&self) -> binder::Result<i32>;
  fn r#getInterfaceVersion(&self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn r#getInterfaceHash(&self) -> binder::Result<String> {
    Ok(HASH.into())
  }
  fn getDefaultImpl() -> IMiSecCamDefaultRef where Self: Sized {
    DEFAULT_IMPL.lock().unwrap().clone()
  }
  fn setDefaultImpl(d: IMiSecCamDefaultRef) -> IMiSecCamDefaultRef where Self: Sized {
    std::mem::replace(&mut *DEFAULT_IMPL.lock().unwrap(), d)
  }
}
pub trait IMiSecCamAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "vendor.xiaomi.hardware.seccam.IMiSecCam" }
  fn r#getVersion<'a>(&'a self, _arg_versionType: i32) -> binder::BoxFuture<'a, binder::Result<i32>>;
  fn r#initSecCam<'a>(&'a self, _arg_handle: &'a mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::BoxFuture<'a, binder::Result<i32>>;
  fn r#openSecCam<'a>(&'a self, _arg_cameraId: i32, _arg_callback: &'a binder::Strong<dyn crate::mangled::_6_vendor_6_xiaomi_8_hardware_6_seccam_17_IMiSecCamCallback>) -> binder::BoxFuture<'a, binder::Result<i32>>;
  fn r#getSecImg<'a>(&'a self, _arg_index: i32, _arg_image: &'a mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::BoxFuture<'a, binder::Result<i32>>;
  fn r#closeSecCam<'a>(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>>;
  fn r#getInterfaceVersion<'a>(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
  fn r#getInterfaceHash<'a>(&'a self) -> binder::BoxFuture<'a, binder::Result<String>> {
    Box::pin(async move { Ok(HASH.into()) })
  }
}
#[::async_trait::async_trait]
pub trait IMiSecCamAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "vendor.xiaomi.hardware.seccam.IMiSecCam" }
  async fn r#getVersion(&self, _arg_versionType: i32) -> binder::Result<i32>;
  async fn r#initSecCam(&self, _arg_handle: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<i32>;
  async fn r#openSecCam(&self, _arg_cameraId: i32, _arg_callback: &binder::Strong<dyn crate::mangled::_6_vendor_6_xiaomi_8_hardware_6_seccam_17_IMiSecCamCallback>) -> binder::Result<i32>;
  async fn r#getSecImg(&self, _arg_index: i32, _arg_image: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<i32>;
  async fn r#closeSecCam(&self) -> binder::Result<i32>;
}
impl BnMiSecCam {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IMiSecCam>
  where
    T: IMiSecCamAsyncServer + binder::Interface + Send + Sync + 'static,
    R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
  {
    struct Wrapper<T, R> {
      _inner: T,
      _rt: R,
    }
    impl<T, R> binder::Interface for Wrapper<T, R> where T: binder::Interface, R: Send + Sync {
      fn as_binder(&self) -> binder::SpIBinder { self._inner.as_binder() }
      fn dump(&self, _file: &std::fs::File, _args: &[&std::ffi::CStr]) -> std::result::Result<(), binder::StatusCode> { self._inner.dump(_file, _args) }
    }
    impl<T, R> IMiSecCam for Wrapper<T, R>
    where
      T: IMiSecCamAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#getVersion(&self, _arg_versionType: i32) -> binder::Result<i32> {
        self._rt.block_on(self._inner.r#getVersion(_arg_versionType))
      }
      fn r#initSecCam(&self, _arg_handle: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<i32> {
        self._rt.block_on(self._inner.r#initSecCam(_arg_handle))
      }
      fn r#openSecCam(&self, _arg_cameraId: i32, _arg_callback: &binder::Strong<dyn crate::mangled::_6_vendor_6_xiaomi_8_hardware_6_seccam_17_IMiSecCamCallback>) -> binder::Result<i32> {
        self._rt.block_on(self._inner.r#openSecCam(_arg_cameraId, _arg_callback))
      }
      fn r#getSecImg(&self, _arg_index: i32, _arg_image: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<i32> {
        self._rt.block_on(self._inner.r#getSecImg(_arg_index, _arg_image))
      }
      fn r#closeSecCam(&self) -> binder::Result<i32> {
        self._rt.block_on(self._inner.r#closeSecCam())
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
}
pub trait IMiSecCamDefault: Send + Sync {
  fn r#getVersion(&self, _arg_versionType: i32) -> binder::Result<i32> {
    Err(binder::StatusCode::UNKNOWN_TRANSACTION.into())
  }
  fn r#initSecCam(&self, _arg_handle: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<i32> {
    Err(binder::StatusCode::UNKNOWN_TRANSACTION.into())
  }
  fn r#openSecCam(&self, _arg_cameraId: i32, _arg_callback: &binder::Strong<dyn crate::mangled::_6_vendor_6_xiaomi_8_hardware_6_seccam_17_IMiSecCamCallback>) -> binder::Result<i32> {
    Err(binder::StatusCode::UNKNOWN_TRANSACTION.into())
  }
  fn r#getSecImg(&self, _arg_index: i32, _arg_image: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<i32> {
    Err(binder::StatusCode::UNKNOWN_TRANSACTION.into())
  }
  fn r#closeSecCam(&self) -> binder::Result<i32> {
    Err(binder::StatusCode::UNKNOWN_TRANSACTION.into())
  }
}
pub mod transactions {
  pub const r#getVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#initSecCam: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#openSecCam: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#getSecImg: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#closeSecCam: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
  pub const r#getInterfaceHash: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777213;
}
pub type IMiSecCamDefaultRef = Option<std::sync::Arc<dyn IMiSecCamDefault>>;
use lazy_static::lazy_static;
lazy_static! {
  static ref DEFAULT_IMPL: std::sync::Mutex<IMiSecCamDefaultRef> = std::sync::Mutex::new(None);
}
pub const VERSION: i32 = 1;
pub const HASH: &str = "a8daa897df4ec2807a6b097ce844910c7cd1a81c";
impl BpMiSecCam {
  fn build_parcel_getVersion(&self, _arg_versionType: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_versionType)?;
    Ok(aidl_data)
  }
  fn read_response_getVersion(&self, _arg_versionType: i32, _aidl_reply: std::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<i32> {
    if let Err(binder::StatusCode::UNKNOWN_TRANSACTION) = _aidl_reply {
      if let Some(_aidl_default_impl) = <Self as IMiSecCam>::getDefaultImpl() {
        return _aidl_default_impl.r#getVersion(_arg_versionType);
      }
    }
    let _aidl_reply = _aidl_reply?;
    let _aidl_status: binder::Status = _aidl_reply.read()?;
    if !_aidl_status.is_ok() { return Err(_aidl_status); }
    let _aidl_return: i32 = _aidl_reply.read()?;
    Ok(_aidl_return)
  }
  fn build_parcel_initSecCam(&self, _arg_handle: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_handle)?;
    Ok(aidl_data)
  }
  fn read_response_initSecCam(&self, _arg_handle: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle, _aidl_reply: std::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<i32> {
    if let Err(binder::StatusCode::UNKNOWN_TRANSACTION) = _aidl_reply {
      if let Some(_aidl_default_impl) = <Self as IMiSecCam>::getDefaultImpl() {
        return _aidl_default_impl.r#initSecCam(_arg_handle);
      }
    }
    let _aidl_reply = _aidl_reply?;
    let _aidl_status: binder::Status = _aidl_reply.read()?;
    if !_aidl_status.is_ok() { return Err(_aidl_status); }
    let _aidl_return: i32 = _aidl_reply.read()?;
    _aidl_reply.read_onto(_arg_handle)?;
    Ok(_aidl_return)
  }
  fn build_parcel_openSecCam(&self, _arg_cameraId: i32, _arg_callback: &binder::Strong<dyn crate::mangled::_6_vendor_6_xiaomi_8_hardware_6_seccam_17_IMiSecCamCallback>) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_cameraId)?;
    aidl_data.write(_arg_callback)?;
    Ok(aidl_data)
  }
  fn read_response_openSecCam(&self, _arg_cameraId: i32, _arg_callback: &binder::Strong<dyn crate::mangled::_6_vendor_6_xiaomi_8_hardware_6_seccam_17_IMiSecCamCallback>, _aidl_reply: std::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<i32> {
    if let Err(binder::StatusCode::UNKNOWN_TRANSACTION) = _aidl_reply {
      if let Some(_aidl_default_impl) = <Self as IMiSecCam>::getDefaultImpl() {
        return _aidl_default_impl.r#openSecCam(_arg_cameraId, _arg_callback);
      }
    }
    let _aidl_reply = _aidl_reply?;
    let _aidl_status: binder::Status = _aidl_reply.read()?;
    if !_aidl_status.is_ok() { return Err(_aidl_status); }
    let _aidl_return: i32 = _aidl_reply.read()?;
    Ok(_aidl_return)
  }
  fn build_parcel_getSecImg(&self, _arg_index: i32, _arg_image: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_index)?;
    aidl_data.write(_arg_image)?;
    Ok(aidl_data)
  }
  fn read_response_getSecImg(&self, _arg_index: i32, _arg_image: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle, _aidl_reply: std::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<i32> {
    if let Err(binder::StatusCode::UNKNOWN_TRANSACTION) = _aidl_reply {
      if let Some(_aidl_default_impl) = <Self as IMiSecCam>::getDefaultImpl() {
        return _aidl_default_impl.r#getSecImg(_arg_index, _arg_image);
      }
    }
    let _aidl_reply = _aidl_reply?;
    let _aidl_status: binder::Status = _aidl_reply.read()?;
    if !_aidl_status.is_ok() { return Err(_aidl_status); }
    let _aidl_return: i32 = _aidl_reply.read()?;
    _aidl_reply.read_onto(_arg_image)?;
    Ok(_aidl_return)
  }
  fn build_parcel_closeSecCam(&self) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    Ok(aidl_data)
  }
  fn read_response_closeSecCam(&self, _aidl_reply: std::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<i32> {
    if let Err(binder::StatusCode::UNKNOWN_TRANSACTION) = _aidl_reply {
      if let Some(_aidl_default_impl) = <Self as IMiSecCam>::getDefaultImpl() {
        return _aidl_default_impl.r#closeSecCam();
      }
    }
    let _aidl_reply = _aidl_reply?;
    let _aidl_status: binder::Status = _aidl_reply.read()?;
    if !_aidl_status.is_ok() { return Err(_aidl_status); }
    let _aidl_return: i32 = _aidl_reply.read()?;
    Ok(_aidl_return)
  }
  fn build_parcel_getInterfaceVersion(&self) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    Ok(aidl_data)
  }
  fn read_response_getInterfaceVersion(&self, _aidl_reply: std::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<i32> {
    let _aidl_reply = _aidl_reply?;
    let _aidl_status: binder::Status = _aidl_reply.read()?;
    if !_aidl_status.is_ok() { return Err(_aidl_status); }
    let _aidl_return: i32 = _aidl_reply.read()?;
    self.cached_version.store(_aidl_return, std::sync::atomic::Ordering::Relaxed);
    Ok(_aidl_return)
  }
  fn build_parcel_getInterfaceHash(&self) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    Ok(aidl_data)
  }
  fn read_response_getInterfaceHash(&self, _aidl_reply: std::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<String> {
    let _aidl_reply = _aidl_reply?;
    let _aidl_status: binder::Status = _aidl_reply.read()?;
    if !_aidl_status.is_ok() { return Err(_aidl_status); }
    let _aidl_return: String = _aidl_reply.read()?;
    *self.cached_hash.lock().unwrap() = Some(_aidl_return.clone());
    Ok(_aidl_return)
  }
}
impl IMiSecCam for BpMiSecCam {
  fn r#getVersion(&self, _arg_versionType: i32) -> binder::Result<i32> {
    let _aidl_data = self.build_parcel_getVersion(_arg_versionType)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getVersion, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL);
    self.read_response_getVersion(_arg_versionType, _aidl_reply)
  }
  fn r#initSecCam(&self, _arg_handle: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<i32> {
    let _aidl_data = self.build_parcel_initSecCam(_arg_handle)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#initSecCam, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL);
    self.read_response_initSecCam(_arg_handle, _aidl_reply)
  }
  fn r#openSecCam(&self, _arg_cameraId: i32, _arg_callback: &binder::Strong<dyn crate::mangled::_6_vendor_6_xiaomi_8_hardware_6_seccam_17_IMiSecCamCallback>) -> binder::Result<i32> {
    let _aidl_data = self.build_parcel_openSecCam(_arg_cameraId, _arg_callback)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#openSecCam, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL);
    self.read_response_openSecCam(_arg_cameraId, _arg_callback, _aidl_reply)
  }
  fn r#getSecImg(&self, _arg_index: i32, _arg_image: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<i32> {
    let _aidl_data = self.build_parcel_getSecImg(_arg_index, _arg_image)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSecImg, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL);
    self.read_response_getSecImg(_arg_index, _arg_image, _aidl_reply)
  }
  fn r#closeSecCam(&self) -> binder::Result<i32> {
    let _aidl_data = self.build_parcel_closeSecCam()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#closeSecCam, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL);
    self.read_response_closeSecCam(_aidl_reply)
  }
  fn r#getInterfaceVersion(&self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(std::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
  fn r#getInterfaceHash(&self) -> binder::Result<String> {
    {
      let _aidl_hash_lock = self.cached_hash.lock().unwrap();
      if let Some(ref _aidl_hash) = *_aidl_hash_lock {
        return Ok(_aidl_hash.clone());
      }
    }
    let _aidl_data = self.build_parcel_getInterfaceHash()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceHash, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceHash(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IMiSecCamAsync<P> for BpMiSecCam {
  fn r#getVersion<'a>(&'a self, _arg_versionType: i32) -> binder::BoxFuture<'a, binder::Result<i32>> {
    let _aidl_data = match self.build_parcel_getVersion(_arg_versionType) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(std::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getVersion, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getVersion(_arg_versionType, _aidl_reply)
      }
    )
  }
  fn r#initSecCam<'a>(&'a self, _arg_handle: &'a mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::BoxFuture<'a, binder::Result<i32>> {
    let _aidl_data = match self.build_parcel_initSecCam(_arg_handle) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(std::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#initSecCam, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_initSecCam(_arg_handle, _aidl_reply)
      }
    )
  }
  fn r#openSecCam<'a>(&'a self, _arg_cameraId: i32, _arg_callback: &'a binder::Strong<dyn crate::mangled::_6_vendor_6_xiaomi_8_hardware_6_seccam_17_IMiSecCamCallback>) -> binder::BoxFuture<'a, binder::Result<i32>> {
    let _aidl_data = match self.build_parcel_openSecCam(_arg_cameraId, _arg_callback) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(std::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#openSecCam, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_openSecCam(_arg_cameraId, _arg_callback, _aidl_reply)
      }
    )
  }
  fn r#getSecImg<'a>(&'a self, _arg_index: i32, _arg_image: &'a mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::BoxFuture<'a, binder::Result<i32>> {
    let _aidl_data = match self.build_parcel_getSecImg(_arg_index, _arg_image) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(std::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSecImg, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSecImg(_arg_index, _arg_image, _aidl_reply)
      }
    )
  }
  fn r#closeSecCam<'a>(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    let _aidl_data = match self.build_parcel_closeSecCam() {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(std::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#closeSecCam, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_closeSecCam(_aidl_reply)
      }
    )
  }
  fn r#getInterfaceVersion<'a>(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    let _aidl_version = self.cached_version.load(std::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Box::pin(std::future::ready(Ok(_aidl_version))); }
    let _aidl_data = match self.build_parcel_getInterfaceVersion() {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(std::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getInterfaceVersion(_aidl_reply)
      }
    )
  }
  fn r#getInterfaceHash<'a>(&'a self) -> binder::BoxFuture<'a, binder::Result<String>> {
    {
      let _aidl_hash_lock = self.cached_hash.lock().unwrap();
      if let Some(ref _aidl_hash) = *_aidl_hash_lock {
        return Box::pin(std::future::ready(Ok(_aidl_hash.clone())));
      }
    }
    let _aidl_data = match self.build_parcel_getInterfaceHash() {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(std::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getInterfaceHash, _aidl_data, binder::binder_impl::FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getInterfaceHash(_aidl_reply)
      }
    )
  }
}
impl IMiSecCam for binder::binder_impl::Binder<BnMiSecCam> {
  fn r#getVersion(&self, _arg_versionType: i32) -> binder::Result<i32> { self.0.r#getVersion(_arg_versionType) }
  fn r#initSecCam(&self, _arg_handle: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<i32> { self.0.r#initSecCam(_arg_handle) }
  fn r#openSecCam(&self, _arg_cameraId: i32, _arg_callback: &binder::Strong<dyn crate::mangled::_6_vendor_6_xiaomi_8_hardware_6_seccam_17_IMiSecCamCallback>) -> binder::Result<i32> { self.0.r#openSecCam(_arg_cameraId, _arg_callback) }
  fn r#getSecImg(&self, _arg_index: i32, _arg_image: &mut crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle) -> binder::Result<i32> { self.0.r#getSecImg(_arg_index, _arg_image) }
  fn r#closeSecCam(&self) -> binder::Result<i32> { self.0.r#closeSecCam() }
  fn r#getInterfaceVersion(&self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
  fn r#getInterfaceHash(&self) -> binder::Result<String> { self.0.r#getInterfaceHash() }
}
fn on_transact(_aidl_service: &dyn IMiSecCam, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> std::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#getVersion => {
      let _arg_versionType: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getVersion(_arg_versionType);
      match &_aidl_return {
        Ok(_aidl_return) => {
          _aidl_reply.write(&binder::Status::from(binder::StatusCode::OK))?;
          _aidl_reply.write(_aidl_return)?;
        }
        Err(_aidl_status) => _aidl_reply.write(_aidl_status)?
      }
      Ok(())
    }
    transactions::r#initSecCam => {
      let mut _arg_handle: crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#initSecCam(&mut _arg_handle);
      match &_aidl_return {
        Ok(_aidl_return) => {
          _aidl_reply.write(&binder::Status::from(binder::StatusCode::OK))?;
          _aidl_reply.write(_aidl_return)?;
          _aidl_reply.write(&_arg_handle)?;
        }
        Err(_aidl_status) => _aidl_reply.write(_aidl_status)?
      }
      Ok(())
    }
    transactions::r#openSecCam => {
      let _arg_cameraId: i32 = _aidl_data.read()?;
      let _arg_callback: binder::Strong<dyn crate::mangled::_6_vendor_6_xiaomi_8_hardware_6_seccam_17_IMiSecCamCallback> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#openSecCam(_arg_cameraId, &_arg_callback);
      match &_aidl_return {
        Ok(_aidl_return) => {
          _aidl_reply.write(&binder::Status::from(binder::StatusCode::OK))?;
          _aidl_reply.write(_aidl_return)?;
        }
        Err(_aidl_status) => _aidl_reply.write(_aidl_status)?
      }
      Ok(())
    }
    transactions::r#getSecImg => {
      let _arg_index: i32 = _aidl_data.read()?;
      let mut _arg_image: crate::mangled::_7_android_8_hardware_6_common_12_NativeHandle = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSecImg(_arg_index, &mut _arg_image);
      match &_aidl_return {
        Ok(_aidl_return) => {
          _aidl_reply.write(&binder::Status::from(binder::StatusCode::OK))?;
          _aidl_reply.write(_aidl_return)?;
          _aidl_reply.write(&_arg_image)?;
        }
        Err(_aidl_status) => _aidl_reply.write(_aidl_status)?
      }
      Ok(())
    }
    transactions::r#closeSecCam => {
      let _aidl_return = _aidl_service.r#closeSecCam();
      match &_aidl_return {
        Ok(_aidl_return) => {
          _aidl_reply.write(&binder::Status::from(binder::StatusCode::OK))?;
          _aidl_reply.write(_aidl_return)?;
        }
        Err(_aidl_status) => _aidl_reply.write(_aidl_status)?
      }
      Ok(())
    }
    transactions::r#getInterfaceVersion => {
      let _aidl_return = _aidl_service.r#getInterfaceVersion();
      match &_aidl_return {
        Ok(_aidl_return) => {
          _aidl_reply.write(&binder::Status::from(binder::StatusCode::OK))?;
          _aidl_reply.write(_aidl_return)?;
        }
        Err(_aidl_status) => _aidl_reply.write(_aidl_status)?
      }
      Ok(())
    }
    transactions::r#getInterfaceHash => {
      let _aidl_return = _aidl_service.r#getInterfaceHash();
      match &_aidl_return {
        Ok(_aidl_return) => {
          _aidl_reply.write(&binder::Status::from(binder::StatusCode::OK))?;
          _aidl_reply.write(_aidl_return)?;
        }
        Err(_aidl_status) => _aidl_reply.write(_aidl_status)?
      }
      Ok(())
    }
    _ => Err(binder::StatusCode::UNKNOWN_TRANSACTION)
  }
}
pub(crate) mod mangled {
 pub use super::r#IMiSecCam as _6_vendor_6_xiaomi_8_hardware_6_seccam_9_IMiSecCam;
}
