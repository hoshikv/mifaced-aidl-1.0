package vendor.xiaomi.hardware.seccam;

@VintfStability
interface IMiSecCamCallback {
    void onFrameEvent(int event, int value);
}
