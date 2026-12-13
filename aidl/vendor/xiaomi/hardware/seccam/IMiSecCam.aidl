package vendor.xiaomi.hardware.seccam;

import android.hardware.common.NativeHandle;
import vendor.xiaomi.hardware.seccam.IMiSecCamCallback;

@VintfStability
interface IMiSecCam {
    int getVersion(int versionType);
    int initSecCam(inout NativeHandle handle);
    int openSecCam(int cameraId, in IMiSecCamCallback callback);
    int getSecImg(int index, inout NativeHandle image);
    int closeSecCam();
}
