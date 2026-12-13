use mifaced::{loge, logi, logw};

fn main() {
    logi!("ext_cmd start");
    if !mifaced::unlock::init() {
        loge!("ext_cmd init failed");
        return;
    }
    logi!("ext_cmd init ok");
    let active = mifaced::unlock::set_active_user(8, 0);
    logi!("ext_cmd set_active_user={active} secure={}", mifaced::unlock::is_secure_camera());

    match mifaced::unlock::generate_challenge() {
        Some(challenge) => {
            logi!("ext_cmd challenge={challenge}");
            let revoked = mifaced::unlock::revoke_challenge(challenge);
            logi!("ext_cmd revoke={revoked}");
        }
        None => logw!("ext_cmd generate_challenge failed"),
    }

    let features = mifaced::unlock::get_features();
    logi!("ext_cmd features={features:?}");
    logi!(
        "ext_cmd enrolled={} authenticator={}",
        mifaced::unlock::enrolled_faces(),
        mifaced::unlock::authenticator_id()
    );
}
