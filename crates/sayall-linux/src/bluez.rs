//! BlueZ BLE 设备发现与 ATVV GATT 传输。
//!
//! 阶段 1 提供适配器/设备发现（zbus → org.bluez ObjectManager）；
//! ATVV 特征订阅（AcquireNotify 取 fd 后流式读取 AUDIO/CONTROL 特征）
//! 在阶段 3 实现。服务与特征 UUID 单一来源：`sayall_core::atvv::AtvvUuids`，
//! 与协议层不重复定义。
//!
//! 已知注意点（阶段 3 验证）：BlueZ 对 ATT MTU 的默认协商可能低于
//! ATVV 音频流所需，连接后需显式协商 ≥247。

use crate::PlatformError;
use std::collections::HashMap;
use zbus::zvariant::{ObjectPath, OwnedValue, Value};

/// 一个已发现的蓝牙设备（org.bluez.Device1 摘要）。
#[derive(Debug, Clone, Default)]
pub struct BluetoothDevice {
    /// D-Bus 对象路径，如 /org/bluez/hci0/dev_XX_XX_XX_XX_XX_XX。
    pub path: String,
    pub address: String,
    pub name: String,
    pub paired: bool,
    pub connected: bool,
    /// 远程设备已启用 GATT 时返回 1（服务枚举就绪）。
    pub services_resolved: bool,
    /// 电量百分比（org.bluez.Battery1；仅连接中的设备有值）。
    pub battery: Option<u8>,
    /// Modalias 字符串，如 "bluetooth:v2717p032BdXXXX"（小米 vendor=2717）。
    pub modalias: String,
}

const BLUEZ_SERVICE: &str = "org.bluez";
const DEVICE_IFACE: &str = "org.bluez.Device1";

/// 枚举 BlueZ 管理的全部远程设备（未过滤已配对状态）。
pub fn list_devices() -> Result<Vec<BluetoothDevice>, PlatformError> {
    let conn = zbus::blocking::Connection::system()
        .map_err(|e| PlatformError::Bluez(format!("连接系统总线失败：{e}")))?;
    let reply = conn
        .call_method(
            Some(BLUEZ_SERVICE),
            "/",
            Some("org.freedesktop.DBus.ObjectManager"),
            "GetManagedObjects",
            &(),
        )
        .map_err(|e| PlatformError::Bluez(format!("GetManagedObjects 失败：{e}")))?;

    // HashMap<path, HashMap<iface, HashMap<prop, value>>>
    let body = reply.body();
    let objects: HashMap<ObjectPath<'_>, HashMap<String, HashMap<String, OwnedValue>>> = body
        .deserialize()
        .map_err(|e| PlatformError::Bluez(format!("解析对象树失败：{e}")))?;

    let mut devices = Vec::new();
    for (path, ifaces) in objects {
        let Some(props) = ifaces.get(DEVICE_IFACE) else {
            continue;
        };
        let battery = ifaces
            .get("org.bluez.Battery1")
            .and_then(|b| b.get("Percentage"))
            .and_then(|v| match &**v {
                Value::U16(p) => Some(*p as u8),
                _ => None,
            });
        devices.push(BluetoothDevice {
            path: path.to_string(),
            address: val_str(props, "Address"),
            name: val_str(props, "Name"),
            paired: val_bool(props, "Paired"),
            connected: val_bool(props, "Connected"),
            services_resolved: val_bool(props, "ServicesResolved"),
            battery,
            modalias: val_str(props, "Modalias"),
        });
    }
    devices.sort_by(|a, b| a.address.cmp(&b.address));
    Ok(devices)
}

fn val_str(props: &HashMap<String, OwnedValue>, key: &str) -> String {
    props
        .get(key)
        .and_then(|v| match &**v {
            Value::Str(s) => Some(s.to_string()),
            _ => None,
        })
        .unwrap_or_default()
}

fn val_bool(props: &HashMap<String, OwnedValue>, key: &str) -> bool {
    props
        .get(key)
        .and_then(|v| match &**v {
            Value::Bool(b) => Some(*b),
            _ => None,
        })
        .unwrap_or(false)
}

/// 发起 BlueZ 连接（Device1.Connect）。阻塞至链路建立或超时，
/// HID 与 GATT 服务发现由 BlueZ 后台完成（ServicesResolved 变 true）。
pub fn connect_device(path: &str) -> Result<(), PlatformError> {
    call_device_method(path, "Connect")
}

/// 断开 BlueZ 连接（Device1.Disconnect）。
pub fn disconnect_device(path: &str) -> Result<(), PlatformError> {
    call_device_method(path, "Disconnect")
}

fn call_device_method(path: &str, method: &str) -> Result<(), PlatformError> {
    let conn = zbus::blocking::Connection::system()
        .map_err(|e| PlatformError::Bluez(format!("连接系统总线失败：{e}")))?;
    conn.call_method(
        Some(BLUEZ_SERVICE),
        path,
        Some(DEVICE_IFACE),
        method,
        &(),
    )
    .map_err(|e| PlatformError::Bluez(format!("{method} 失败：{e}")))?;
    Ok(())
}

/// ATVV GATT 传输抽象：连接生命周期与特征流。
///
/// 阶段 3 实现（BlueZ GATT API：`org.bluez.GattCharacteristic1` 的
/// `AcquireNotify` 返回 fd，直读比 D-Bus 逐通知高效得多）：
/// - `connect`：连接设备、等待 ServicesResolved、按 [`AtvvUuids::SERVICE`]
///   定位服务与三个特征、协商 ATT MTU ≥ 247；
/// - `control_events`：CONTROL 特征通知 → `AtvvControlEvent::parse`；
/// - `audio_packets`：AUDIO 特征通知 → `FrameAccumulator` 解帧；
/// - `send`：TRANSMIT 特征写（命令下行）。
pub trait AtvvTransport {
    type Error;

    fn connect(&mut self, address: &str) -> Result<(), Self::Error>;
    fn send(&mut self, bytes: &[u8]) -> Result<(), Self::Error>;
    fn disconnect(&mut self) -> Result<(), Self::Error>;
}

/// ATVV 服务/特征 UUID 的便捷转发（供上层与 D-Bus 过滤复用）。
pub mod atvv {
    use sayall_core::atvv::AtvvUuids;
    pub const SERVICE: &str = AtvvUuids::SERVICE;
    pub const TRANSMIT: &str = AtvvUuids::TRANSMIT;
    pub const AUDIO: &str = AtvvUuids::AUDIO;
    pub const CONTROL: &str = AtvvUuids::CONTROL;
}
