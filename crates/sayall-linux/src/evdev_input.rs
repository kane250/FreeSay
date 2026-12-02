//! 遥控器 HID 按键捕获。
//!
//! Linux 上蓝牙 HID 由 BlueZ 映射为 evdev 节点，普通按键与遥控器
//! 专有键（返回/音量±/电源）全部对用户态可见——Windows 版需要
//! 提权 Helper + HID 报告层截获才能拿到的问题域在此不存在。
//!
//! 设备定位：蓝牙输入节点的 `uniq` 即设备 MAC 地址，`name` 含
//! 型号名（如 "Mi Smart Remote…"）。访问 `/dev/input/event*` 需要
//! input 组成员资格或 udev ACL（安装步骤，见项目 README）。

use crate::PlatformError;
use evdev::{Device, EventType, InputEvent};
use std::fs;
use std::path::PathBuf;

/// 捕获到的遥控器按键事件（repeat 已过滤）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoteKeyEvent {
    /// linux/input-event-codes.h 键码。
    pub code: u16,
    /// true = 按下，false = 松开。
    pub down: bool,
}

/// 已打开的遥控器输入节点。
pub struct RemoteInputDevice {
    pub path: PathBuf,
    pub name: String,
    pub phys: String,
    /// 蓝牙设备此字段为 MAC 地址。
    pub uniq: String,
    device: Device,
}

/// 列出可打开的全部 evdev 设备（打开失败的节点记入警告——
/// 无权限时是整片打不开，提示安装步骤）。
///
/// ydotoold 注入的虚拟设备**默认排除**：FreeSay 自己注入的键
/// （如语音键右 Alt）会回流到该节点，捕获层若不过滤会自己
/// 触发自己（回环）。真遥控器节点不受影响。
pub fn open_devices() -> Result<(Vec<RemoteInputDevice>, Vec<String>), PlatformError> {
    const YDOTOOLD_DEVICE: &str = "ydotoold virtual device";

    let total = fs::read_dir("/dev/input")
        .map_err(|e| PlatformError::Evdev(format!("读取 /dev/input 失败：{e}")))?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().starts_with("event"))
        .count();

    let mut opened = Vec::new();
    let mut warnings = Vec::new();
    for (path, device) in evdev::enumerate() {
        let name = device.name().unwrap_or_default().to_string();
        let phys = device.physical_path().map(|s| s.to_string()).unwrap_or_default();
        let uniq = device.unique_name().map(|s| s.to_string()).unwrap_or_default();
        if name == YDOTOOLD_DEVICE {
            continue; // 自家注入通道，见函数 doc
        }
        opened.push(RemoteInputDevice {
            path,
            name,
            phys,
            uniq,
            device,
        });
    }
    if opened.is_empty() && total > 0 {
        warnings.push(format!(
            "/dev/input 下有 {total} 个 event 节点但一个都打不开，\
             大概率缺权限：sudo usermod -aG input $USER 后重新登录"
        ));
    }
    Ok((opened, warnings))
}

/// 按 MAC（uniq）或名称子串定位遥控器输入节点。
/// 蓝牙 HID 可能注册多个节点（键盘/消费面板/鼠标），全部返回，
/// 由调用方聚合按键流。
pub fn find_remote_devices(
    mac: Option<&str>,
    name_contains: Option<&str>,
) -> Result<Vec<RemoteInputDevice>, PlatformError> {
    let (mut devices, _) = open_devices()?;
    if let Some(mac) = mac {
        let mac = mac.to_ascii_uppercase().replace('-', ":");
        devices.retain(|d| d.uniq.to_ascii_uppercase().replace('-', ":") == mac);
    }
    if let Some(frag) = name_contains {
        let frag = frag.to_ascii_lowercase();
        devices.retain(|d| d.name.to_ascii_lowercase().contains(&frag));
    }
    Ok(devices)
}

impl RemoteInputDevice {
    /// 阻塞读取下一个有效按键事件（过滤 SYN 与 repeat）。
    pub fn next_key_event(&mut self) -> Result<RemoteKeyEvent, PlatformError> {
        loop {
            for ev in self
                .device
                .fetch_events()
                .map_err(|e| PlatformError::Evdev(e.to_string()))?
            {
                if let Some(ev) = as_key_event(ev) {
                    return Ok(ev);
                }
            }
        }
    }
}

/// 过滤规则：仅 KEY 事件、非 repeat（value==2）、非 SYN。
fn as_key_event(ev: InputEvent) -> Option<RemoteKeyEvent> {
    if ev.event_type() != EventType::KEY {
        return None;
    }
    match ev.value() {
        1 => Some(RemoteKeyEvent {
            code: ev.code(),
            down: true,
        }),
        0 => Some(RemoteKeyEvent {
            code: ev.code(),
            down: false,
        }),
        _ => None, // 2 = repeat，忽略
    }
}
