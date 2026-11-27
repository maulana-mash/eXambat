mod ws_client;

use jni::objects::{JClass, JObject, JString};
use jni::sys::{jboolean, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use serde_json::json;

fn get_string(env: &mut JNIEnv, input: JString) -> String {
    env.get_string(&input)
        .map(|s| s.into())
        .unwrap_or_default()
}

fn to_jstring(env: &mut JNIEnv, text: &str) -> jstring {
    env.new_string(text)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_id_mashmaulana_cbtguard_RustBridge_nativeParseLaunchInput(
    mut env: JNIEnv,
    _class: JClass,
    raw: JString,
) -> jstring {
    let input = get_string(&mut env, raw);
    let out = match cbt_core::parse_launch_input(&input) {
        Ok(target) => json!({ "ok": true, "data": target }).to_string(),
        Err(err) => json!({ "ok": false, "error": err }).to_string(),
    };
    to_jstring(&mut env, &out)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_id_mashmaulana_cbtguard_RustBridge_nativeVerifyExitInput(
    mut env: JNIEnv,
    _class: JClass,
    sid: JString,
    raw_input: JString,
    expected_hash: JString,
) -> jboolean {
    let sid_s = get_string(&mut env, sid);
    let inp_s = get_string(&mut env, raw_input);
    let hash_s = get_string(&mut env, expected_hash);
    if cbt_core::verify_exit_input(&sid_s, &inp_s, &hash_s) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_id_mashmaulana_cbtguard_RustBridge_nativeIsFormSubmitted(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jboolean {
    let u = get_string(&mut env, url);
    if cbt_core::is_google_form_submitted(&u) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_id_mashmaulana_cbtguard_RustBridge_nativeIsNavigationAllowed(
    mut env: JNIEnv,
    _class: JClass,
    target_url: JString,
    exam_root_url: JString,
) -> jboolean {
    let target = get_string(&mut env, target_url);
    let root = get_string(&mut env, exam_root_url);
    if cbt_core::is_navigation_allowed(&target, &root) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_id_mashmaulana_cbtguard_RustBridge_nativeStartSessionClient(
    mut env: JNIEnv,
    _class: JClass,
    ws_url: JString,
    sid: JString,
    client_id: JString,
    name: JString,
    absen: JString,
    callback: JObject,
) {
    let ws = get_string(&mut env, ws_url);
    let sid_s = get_string(&mut env, sid);
    let cid = get_string(&mut env, client_id);
    let name_s = get_string(&mut env, name);
    let absen_s = get_string(&mut env, absen);

    let Ok(vm) = env.get_java_vm() else {
        return;
    };
    let Ok(global_cb) = env.new_global_ref(callback) else {
        return;
    };

    ws_client::start_client(vm, global_cb, ws, sid_s, cid, name_s, absen_s);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_id_mashmaulana_cbtguard_RustBridge_nativeSendClientMessage(
    mut env: JNIEnv,
    _class: JClass,
    json_msg: JString,
) -> jboolean {
    let msg = get_string(&mut env, json_msg);
    if ws_client::send_raw_json(msg) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_id_mashmaulana_cbtguard_RustBridge_nativeStopSessionClient(
    _env: JNIEnv,
    _class: JClass,
) {
    ws_client::stop_client();
}
