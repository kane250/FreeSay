//! 通过 ydotool CLI 注入按键与文本。
//!
//! 选 CLI 子进程而非 socket 私有协议：ydotool 1.0 的 socket 协议无
//! 稳定性承诺，CLI 参数面稳定；按键注入为低频操作，进程开销可忽略。
//! （如后续需要亚毫秒注入，再切换为 socket 协议直连。）
//!
//! 语音会话约束沿袭 TECHNICAL.md：PTT 键的按下与抬起必须成对，
//! 断连、取消、退出统一经 [`PttKey::drop`] 释放。

use crate::PlatformError;
use std::process::Command;

/// evdev 键码（linux/input-event-codes.h）——wowtype 可配置的语音键全集。
pub mod key {
    /// 右 Alt（wowtype 语音默认键）。
    pub const KEY_RIGHTALT: u16 = 100;
    /// 右 Ctrl（wowtype 语音可选键，豆包习惯位）。
    pub const KEY_RIGHTCTRL: u16 = 97;
    /// 菜单键（wowtype 语音可选键）。
    pub const KEY_COMPOSE: u16 = 127;
    pub const KEY_F8: u16 = 66;
    pub const KEY_F9: u16 = 67;
    pub const KEY_F10: u16 = 68;
    /// 右 Alt 的字符串形态（与 wowtype 设置页文案对齐）。
    pub const KEY_RIGHTALT_NAME: &str = "右 Alt";
    pub const KEY_RIGHTCTRL_NAME: &str = "右 Ctrl";
}

fn run(args: &[&str]) -> Result<(), PlatformError> {
    let status = Command::new("ydotool")
        .args(args)
        .status()
        .map_err(|e| PlatformError::Ydotool(format!("无法启动 ydotool：{e}")))?;
    if !status.success() {
        return Err(PlatformError::Ydotool(format!(
            "ydotool {:?} 退出码 {:?}",
            args,
            status.code()
        )));
    }
    Ok(())
}

/// 按下键。
pub fn key_down(code: u16) -> Result<(), PlatformError> {
    run(&["key", &format!("{code}:1")])
}

/// 松开键。
pub fn key_up(code: u16) -> Result<(), PlatformError> {
    run(&["key", &format!("{code}:0")])
}

/// 注入文本（uinput 键序列，等价手打；焦点框内生效）。
pub fn type_text(text: &str) -> Result<(), PlatformError> {
    run(&["type", text])
}

/// 语音 PTT 键：确保 down/up 成对，异常路径经 Drop 统一释放。
#[derive(Debug)]
pub struct PttKey {
    code: u16,
    pressed: bool,
}

impl PttKey {
    pub fn new(code: u16) -> Self {
        Self {
            code,
            pressed: false,
        }
    }

    pub fn press(&mut self) -> Result<(), PlatformError> {
        if !self.pressed {
            key_down(self.code)?;
            self.pressed = true;
        }
        Ok(())
    }

    pub fn release(&mut self) -> Result<(), PlatformError> {
        if self.pressed {
            let r = key_up(self.code);
            self.pressed = false;
            r?;
        }
        Ok(())
    }

    pub fn is_pressed(&self) -> bool {
        self.pressed
    }
}

impl Drop for PttKey {
    fn drop(&mut self) {
        let _ = self.release();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ptt_key_pairing() {
        // 无 ydotoold 环境下 release 必须幂等且不 panic（Drop 兜底）。
        let mut ptt = PttKey::new(key::KEY_RIGHTALT);
        assert!(!ptt.is_pressed());
        let _ = ptt.press();
        let _ = ptt.release();
        let _ = ptt.release();
        assert!(!ptt.is_pressed());
    }
}
