# mifaced-aidl-marble

OPlus/ColorOS-compatible Rust AIDL Face HAL (`android.hardware.biometrics.face.IFace/default` V3) for `marble`, combining the OPlus enrollment policy & preview-surface parking layer from `oplus-mifaced-rs` with the reverse-engineered `seccammil` `0x80xx` QSEECom TA protocol from `marble`'s `/vendor/lib64/libmiface.so` (`miface-hidl-rs`).

> **Note**: Stock `marble` `/vendor/firmware_mnt/image/` does not include `seccammil.mdt` or `facemodel.bin`. This HAL faithfully implements the `libmiface.so` `0x80xx` TA protocol for devices/firmware with `seccammil` TA support.

## Build

```bash
./build.sh
```

Output: `target/aarch64-linux-android/release/mifaced` (linked against Android NDK API 32).
