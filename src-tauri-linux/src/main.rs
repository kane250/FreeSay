//! FreeSay Linux 壳（阶段 2 最小可运行路径）。
//!
//! 与 Windows 版共享同一 Vue 构建产物（`../dist`）；命令面对齐
//! `src-tauri/src/lib.rs` 的 invoke_handler 名单：
//! - `get_runtime_snapshot` 真实现：Linux 平台快照（能力字段取
//!   sayall-linux 实测值，连接/音频/按键子系统填初始态）；
//! - 其余命令由 `stubs_generated` 以 `not_implemented_on_linux`
//!   stub 返回，随移植推进逐个替换为真实现（替换时同步更新
//!   本文件 generate_handler 名单与 stub 文件）。

mod stubs_generated;

use serde_json::{json, Value};

/// ydotool CLI 是否可用（sendInputReady 的实测来源）。
fn ydotool_available() -> bool {
    std::process::Command::new("ydotool")
        .arg("help")
        .output()
        .is_ok()
}

/// 对齐 Windows 版 PlatformSnapshot 的 serde 契约（camelCase 字段，
/// 枚举值 snake_case 按各类型自身的 rename 约定）。字段名保持不变，
/// 平台语义按 Linux 重新解释。
#[tauri::command]
fn get_runtime_snapshot() -> Value {
    let ble_scan_available = sayall_linux::bluez::list_devices().is_ok();
    let raw_input_ready = sayall_linux::evdev_input::open_devices()
        .map(|(devices, _)| !devices.is_empty())
        .unwrap_or(false);
    let (ime_ready, ime_name) = match sayall_linux::fcitx::current_input_method() {
        Ok(Some(name)) => (name == "wowtype", name),
        _ => (false, String::new()),
    };
    let _ = ime_name; // 快照暂不透出输入法名，诊断面板启用后再暴露。

    json!({
        "platform": "linux",
        "windowsApiAvailable": false,
        "bleScanAvailable": ble_scan_available,
        "bleVoiceReady": ime_ready,
        "wasapiReady": false, // 字段名保留前端契约；Linux 音频由 audio 字段表达
        "rawInputReady": raw_input_ready,
        "sendInputReady": ydotool_available(),
        "verificationStatus": "linux-shell",
        "connection": {
            "phase": "idle",
            "batteryLevel": null,
            "remoteName": null,
            "remoteModel": "unknown",
            "remoteToken": null,
            "capabilities": null,
            "voiceState": "idle",
            "decodedSamples": 0,
            "voiceAudioHealth": "unknown",
            "voiceAudioRateHz": null,
            "generation": 0,
            "reconnectAttempt": 0,
            "powerNotificationsAvailable": false,
            "lastError": null
        },
        "audio": {
            "phase": "unconfigured",
            "selectedEndpointId": null,
            "selectedEndpointName": null,
            "queuedSamples": 0,
            "submittedSamples": 0,
            "generation": 0,
            "lastError": null
        },
        "rawInput": {
            "phase": "stopped",
            "matchedDeviceCount": 0,
            "rawEventCount": 0,
            "semanticEdgeCount": 0,
            "lastButton": null,
            "lastIsPressed": null,
            "activeButtons": [],
            "lastError": null,
            "staleRemoteEventCount": 0
        },
        "buttonMapping": {
            "enabled": false,
            "gateActive": false,
            "listenerActive": false,
            "swallowedEdges": 0,
            "leakedDowns": 0,
            "firedGestures": 0,
            "lastFired": null,
            "lastError": null
        }
    })
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_runtime_snapshot,
            stubs_generated::activate_app_for_learning,
            stubs_generated::begin_key_observation,
            stubs_generated::bond_health,
            stubs_generated::cancel_macro,
            stubs_generated::check_app_update,
            stubs_generated::clear_membership_payment_handoff,
            stubs_generated::clear_membership_purchase,
            stubs_generated::complete_onboarding,
            stubs_generated::complete_runtime_simulation_smoke,
            stubs_generated::connect_agent_client,
            stubs_generated::connect_remote,
            stubs_generated::copy_mapping_profile,
            stubs_generated::create_agent_authorization,
            stubs_generated::create_membership_payment_handoff,
            stubs_generated::delete_all_transcripts,
            stubs_generated::delete_macro,
            stubs_generated::delete_mapping_profile,
            stubs_generated::delete_transcript,
            stubs_generated::delete_transcript_application,
            stubs_generated::delete_transcript_recording,
            stubs_generated::disable_rc003_capture,
            stubs_generated::disconnect_remote,
            stubs_generated::enable_rc003_capture,
            stubs_generated::end_key_observation,
            stubs_generated::expire_membership_payment_handoff,
            stubs_generated::export_button_mapping_configuration,
            stubs_generated::export_combined_actions,
            stubs_generated::export_transcript_audio,
            stubs_generated::get_active_mapping_profile,
            stubs_generated::get_agent_access_snapshot,
            stubs_generated::get_app_icon,
            stubs_generated::get_application_icon,
            stubs_generated::get_application_language,
            stubs_generated::get_app_update_preferences,
            stubs_generated::get_audio_snapshot,
            stubs_generated::get_button_mappings,
            stubs_generated::get_button_mapping_snapshot,
            stubs_generated::get_capture_support,
            stubs_generated::get_combined_actions,
            stubs_generated::get_connection_snapshot,
            stubs_generated::get_diagnostic_report,
            stubs_generated::get_gain_db,
            stubs_generated::get_ime_status,
            stubs_generated::get_launch_at_login,
            stubs_generated::get_lock_mapping_selection,
            stubs_generated::get_macro_run_status,
            stubs_generated::get_membership_catalog,
            stubs_generated::get_membership_environment,
            stubs_generated::get_membership_payment_handoff,
            stubs_generated::get_membership_snapshot,
            stubs_generated::get_onboarding_state,
            stubs_generated::get_open_window_at_launch,
            stubs_generated::get_other_voice_hotkey,
            stubs_generated::get_raw_input_snapshot,
            stubs_generated::get_rc003_bridge_snapshot,
            stubs_generated::get_rc003_task_status,
            stubs_generated::get_runtime_simulation_options,
            stubs_generated::get_send_input_snapshot,
            stubs_generated::get_system_accent_color,
            stubs_generated::get_theme_preference,
            stubs_generated::get_transcript_audio,
            stubs_generated::get_transcript_history,
            stubs_generated::get_usage_profile,
            stubs_generated::get_voice_hold_hotkey,
            stubs_generated::get_voice_input_tool,
            stubs_generated::get_vokie_installation,
            stubs_generated::go_back_recommendations,
            stubs_generated::hide_main_window,
            stubs_generated::hide_main_window_from_title_bar,
            stubs_generated::hide_recommendations,
            stubs_generated::import_button_mapping_configuration,
            stubs_generated::import_combined_actions,
            stubs_generated::install_app_update,
            stubs_generated::launch_vokie,
            stubs_generated::learn_focus_point,
            stubs_generated::learn_focus_target,
            stubs_generated::learn_scroll_region,
            stubs_generated::list_audio_endpoints,
            stubs_generated::list_preset_apps,
            stubs_generated::logout_membership,
            stubs_generated::macro_references,
            stubs_generated::open_log_directory,
            stubs_generated::open_membership_checkout,
            stubs_generated::open_membership_external_url,
            stubs_generated::open_membership_link,
            stubs_generated::open_membership_payment_scheme,
            stubs_generated::open_recommendations_website,
            stubs_generated::open_windows_settings,
            stubs_generated::pair_guard_note_removal,
            stubs_generated::pair_guard_pending,
            stubs_generated::pick_custom_app,
            stubs_generated::purchase_membership,
            stubs_generated::redeem_membership,
            stubs_generated::refresh_membership,
            stubs_generated::refresh_membership_payment_handoff,
            stubs_generated::refresh_membership_purchase,
            stubs_generated::remove_agent_client,
            stubs_generated::report_frontend_event,
            stubs_generated::report_theme_result,
            stubs_generated::reset_button_mappings,
            stubs_generated::restart_onboarding,
            stubs_generated::retry_recommendations,
            stubs_generated::revoke_agent_authorization,
            stubs_generated::run_runtime_simulation_voice_session,
            stubs_generated::save_button_mappings,
            stubs_generated::save_macro,
            stubs_generated::save_onboarding_step,
            stubs_generated::scan_paired_remotes,
            stubs_generated::scan_registered_apps,
            stubs_generated::select_audio_endpoint,
            stubs_generated::set_active_mapping_profile,
            stubs_generated::set_agent_access_enabled,
            stubs_generated::set_app_icon,
            stubs_generated::set_application_language,
            stubs_generated::set_app_update_preferences,
            stubs_generated::set_gain_db,
            stubs_generated::set_launch_at_login,
            stubs_generated::set_lock_mapping_selection,
            stubs_generated::set_mapping_suspension,
            stubs_generated::set_open_window_at_launch,
            stubs_generated::set_other_voice_hotkey,
            stubs_generated::set_theme_preference,
            stubs_generated::set_transcript_audio_recording_enabled,
            stubs_generated::set_transcript_history_enabled,
            stubs_generated::set_voice_hold_hotkey,
            stubs_generated::set_voice_input_tool,
            stubs_generated::show_recommendations,
            stubs_generated::stage_onboarding_voice_binding,
            stubs_generated::start_membership_email_login,
            stubs_generated::start_raw_input,
            stubs_generated::start_shortcut_capture,
            stubs_generated::stop_raw_input,
            stubs_generated::stop_shortcut_capture,
            stubs_generated::take_update_completed_version,
            stubs_generated::test_app_focus,
            stubs_generated::test_button_mapping,
            stubs_generated::test_macro,
            stubs_generated::test_macro_definition,
            stubs_generated::test_macro_step,
            stubs_generated::test_scroll_region,
            stubs_generated::verify_membership_email_login,
        ])
        .run(tauri::generate_context!())
        .expect("FreeSay linux shell failed to start");
}
