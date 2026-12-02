//! 连接页命令的 Linux 实现（bridge.ts 契约：PairedRemote/ConnectionSnapshot camelCase）。
//!
//! 与 Windows 版的差异：Linux 无配对残留问题域，`pair_guard_*` 恒返回
//! 无残留；`bond_health` 无注册表可查，恒报健康（BlueZ 无"加密记录写 0"病）。

use sayall_linux::PlatformError;
use serde::{Deserialize, Serialize};
use sayall_linux::bluez::{self, BluetoothDevice};

/// bridge.ts `PairedRemote`（camelCase）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairedRemote {
    pub id: String,
    pub name: String,
    pub model: &'static str,
    pub is_supported_candidate: bool,
    pub token: String,
}

/// Modalias vendor 判定：小米（0x2717）为受支持候选。
fn is_xiaomi(dev: &BluetoothDevice) -> bool {
    dev.modalias
        .split(':')
        .nth(1)
        .and_then(|vp| vp.get(1..5))
        .map(|v| v.eq_ignore_ascii_case("2717"))
        .unwrap_or(false)
        || dev.name.contains("RC001")
        || dev.name.contains("RC003")
}

/// 型号判定（RC003 优先精确匹配；RC001 兼容 Mi Smart Remote 命名）。
fn model_of(dev: &BluetoothDevice) -> &'static str {
    let name = dev.name.to_ascii_uppercase();
    if name.contains("RC003") {
        "rc003"
    } else if name.contains("RC001") || dev.name.contains("Mi Smart Remote") {
        "rc001"
    } else {
        "unknown"
    }
}

/// 设备稳定令牌：与 Windows 版同款 FNV-1a 64 低 32 位。
/// Linux 输入统一为 MAC 地址（归一化小写冒号分隔），壳内自洽即可。
pub fn device_token(address: &str) -> String {
    let normalized = address.trim().to_ascii_lowercase();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in normalized.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{:08x}", (hash & 0xffff_ffff) as u32)
}

/// bridge.ts `ConnectionSnapshot`（camelCase 字段，phase 值 snake_case）。
#[derive(Debug, Clone, Serialize)]
pub struct ConnectionSnapshot {
    #[serde(rename = "phase")]
    pub phase: &'static str,
    #[serde(rename = "batteryLevel")]
    pub battery_level: Option<u8>,
    #[serde(rename = "remoteName")]
    pub remote_name: Option<String>,
    #[serde(rename = "remoteModel")]
    pub remote_model: &'static str,
    #[serde(rename = "remoteToken")]
    pub remote_token: Option<String>,
    #[serde(rename = "capabilities")]
    pub capabilities: Option<serde_json::Value>,
    #[serde(rename = "voiceState")]
    pub voice_state: &'static str,
    #[serde(rename = "decodedSamples")]
    pub decoded_samples: u64,
    #[serde(rename = "voiceAudioHealth")]
    pub voice_audio_health: &'static str,
    #[serde(rename = "voiceAudioRateHz")]
    pub voice_audio_rate_hz: Option<u32>,
    #[serde(rename = "generation")]
    pub generation: u64,
    #[serde(rename = "reconnectAttempt")]
    pub reconnect_attempt: u32,
    #[serde(rename = "powerNotificationsAvailable")]
    pub power_notifications_available: bool,
    #[serde(rename = "lastError")]
    pub last_error: Option<String>,
}

fn snapshot_for(device: Option<&BluetoothDevice>) -> ConnectionSnapshot {
    match device {
        Some(dev) => ConnectionSnapshot {
            // BlueZ 链路已通即稳态 ready；ATVV 语音会话由阶段 3 接入后细化。
            phase: if dev.services_resolved { "ready" } else { "connecting" },
            battery_level: dev.battery,
            remote_name: Some(dev.name.clone()),
            remote_model: model_of(dev),
            remote_token: Some(device_token(&dev.address)),
            capabilities: None,
            voice_state: "idle",
            decoded_samples: 0,
            voice_audio_health: "unknown",
            voice_audio_rate_hz: None,
            generation: 0,
            reconnect_attempt: 0,
            power_notifications_available: false,
            last_error: None,
        },
        None => ConnectionSnapshot {
            phase: "idle",
            battery_level: None,
            remote_name: None,
            remote_model: "unknown",
            remote_token: None,
            capabilities: None,
            voice_state: "idle",
            decoded_samples: 0,
            voice_audio_health: "unknown",
            voice_audio_rate_hz: None,
            generation: 0,
            reconnect_attempt: 0,
            power_notifications_available: false,
            last_error: None,
        },
    }
}

fn find_by_address(address: &str) -> Result<Option<BluetoothDevice>, PlatformError> {
    Ok(bluez::list_devices()?
        .into_iter()
        .find(|d| d.address.eq_ignore_ascii_case(address)))
}

#[tauri::command]
pub fn scan_paired_remotes() -> Result<Vec<PairedRemote>, String> {
    let devices = bluez::list_devices().map_err(|e| e.to_string())?;
    let remotes: Vec<PairedRemote> = devices
        .iter()
        .filter(|d| d.paired)
        .map(|d| PairedRemote {
            id: d.address.clone(),
            name: if d.name.is_empty() {
                d.address.clone()
            } else {
                d.name.clone()
            },
            model: model_of(d),
            is_supported_candidate: is_xiaomi(d),
            token: device_token(&d.address),
        })
        .collect();
    Ok(remotes)
}

#[tauri::command]
pub fn get_connection_snapshot() -> Result<ConnectionSnapshot, String> {
    let devices = bluez::list_devices().map_err(|e| e.to_string())?;
    let connected = devices
        .iter()
        .find(|d| d.connected && d.paired);
    Ok(snapshot_for(connected))
}

#[tauri::command]
pub fn connect_remote(device_id: String) -> Result<ConnectionSnapshot, String> {
    let dev = find_by_address(&device_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("BlueZ 中找不到设备 {device_id}"))?;
    if !dev.connected {
        bluez::connect_device(&dev.path).map_err(|e| e.to_string())?;
    }
    let refreshed = find_by_address(&device_id)
        .map_err(|e| e.to_string())?
        .unwrap_or(dev);
    Ok(snapshot_for(Some(&refreshed)))
}

#[tauri::command]
pub fn disconnect_remote() -> Result<ConnectionSnapshot, String> {
    let devices = bluez::list_devices().map_err(|e| e.to_string())?;
    if let Some(dev) = devices.iter().find(|d| d.connected) {
        bluez::disconnect_device(&dev.path).map_err(|e| e.to_string())?;
    }
    Ok(snapshot_for(None))
}

/// Windows 配对残留守护在 Linux 的问题域不存在：恒无残留。
#[tauri::command]
pub fn pair_guard_pending() -> bool {
    false
}

#[tauri::command]
pub fn pair_guard_note_removal() -> bool {
    false
}

/// 蓝牙加密记录健康（Windows 注册表 KeyLength 病）：BlueZ 无此问题，恒健康。
#[tauri::command]
pub fn bond_health(device_id: String, repair: bool) -> Result<BondHealth, String> {
    let _ = (device_id, repair);
    Ok(BondHealth {
        result: "healthy".into(),
        key_length: None,
        ltk_len: 16,
        ltk_all_zero: false,
        service: "bluez".into(),
    })
}

/// bridge.ts `BondHealth`（此接口为 snake_case 特例）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BondHealth {
    pub result: String,
    pub key_length: Option<u8>,
    pub ltk_len: u32,
    pub ltk_all_zero: bool,
    pub service: String,
}
