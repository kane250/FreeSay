//! sayall-linux：FreeSay 的 Linux（Manjaro/KDE/Wayland）平台层。
//!
//! 模块与 `sayall-windows` 的职责对应，但问题域大幅缩小：Linux 上
//! 蓝牙 HID 按键全部经 evdev 对用户态可见，不存在 Windows 版的
//! 提权 Helper、HID 报告层截获与蓝牙加密记录自愈。
//!
//! | 模块 | 职责 | Windows 对应 |
//! | --- | --- | --- |
//! | [`ydotool`] | 按键/文本注入（uinput 层，Wayland 唯一可靠路径） | SendInput |
//! | [`fcitx`] | fcitx5 输入法状态前置检查（语音键仅中文态生效） | ime.rs 输入法检测 |
//! | [`evdev_input`] | 遥控器按键捕获 | Raw Input + Helper |
//! | [`bluez`] | BLE 设备发现与 ATVV GATT 传输 | WinRT BLE GATT |
//! | [`audio`] | PipeWire 虚拟麦克风源生命周期 + PCM 写入接口 | WASAPI + VB-CABLE |

pub mod audio;
pub mod bluez;
pub mod evdev_input;
pub mod fcitx;
pub mod ydotool;

use thiserror::Error;

/// Linux 平台层统一错误。
#[derive(Debug, Error)]
pub enum PlatformError {
    #[error("ydotool 不可用：{0}（确认 ydotoold 服务已启动）")]
    Ydotool(String),

    #[error("fcitx5 调用失败：{0}")]
    Fcitx(String),

    #[error("evdev 访问失败：{0}（需要 input 组权限或 udev 规则）")]
    Evdev(String),

    #[error("BlueZ 操作失败：{0}")]
    Bluez(String),

    #[error("音频/PipeWire 操作失败：{0}")]
    Audio(String),
}
