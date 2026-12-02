//! PipeWire 虚拟麦克风源生命周期与 PCM 写入接口。
//!
//! 已实证方案：`module-null-sink` 建 sink，其 `.monitor` 即虚拟麦克风；
//! 语音会话期间把默认源切到 monitor，wowtype（或任何按 default 打开
//! 录音设备的程序）就会录到遥控器音频，会话结束恢复原默认源。
//!
//! ATVV 解码后的 PCM 为 16kHz 单声道 s16le——与 wowtype 录音流格式
//! 逐位一致，零重采样（2026-12-02 本机实测峰值 12004≈注入 12000）。

use crate::PlatformError;
use std::process::Command;

/// ATVV → wowtype 的音频格式（协议层固定值，勿改）。
pub const PCM_SAMPLE_RATE: u32 = 16_000;
pub const PCM_CHANNELS: u16 = 1;

/// 虚拟设备命名（FreeSay 启动即建、退出即销毁，无残留）。
pub const SINK_NAME: &str = "freesay";
pub const SINK_DESC: &str = "FreeSay Remote Mic";
pub const MONITOR_NAME: &str = "freesay.monitor";

fn pactl(args: &[&str]) -> Result<String, PlatformError> {
    let out = Command::new("pactl")
        .args(args)
        .output()
        .map_err(|e| PlatformError::Audio(format!("无法启动 pactl：{e}")))?;
    if !out.status.success() {
        return Err(PlatformError::Audio(format!(
            "pactl {:?} 失败：{}",
            args,
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// 虚拟麦克风源：建/切换/恢复/销毁的会话生命周期容器。
#[derive(Debug, Default)]
pub struct VirtualMic {
    module_index: Option<u32>,
    previous_default_source: Option<String>,
}

impl VirtualMic {
    /// 创建虚拟源（幂等：已创建则复用）。
    pub fn create(&mut self) -> Result<(), PlatformError> {
        if self.module_index.is_some() {
            return Ok(());
        }
        let stdout = pactl(&[
            "load-module",
            "module-null-sink",
            &format!("sink_name={SINK_NAME}"),
            &format!("sink_properties=device.description={SINK_DESC}"),
        ])?;
        let index: u32 = stdout
            .trim()
            .parse()
            .map_err(|_| PlatformError::Audio(format!("无法解析模块索引：{stdout:?}")))?;
        self.module_index = Some(index);
        Ok(())
    }

    /// 语音会话开始：记录原默认源并把默认源切到虚拟 monitor。
    /// 必须在注入语音键**之前**调用——录音器启动打开设备时才能
    /// 解析到虚拟源（wowtype 按 default 打开，已实证跟随切换）。
    pub fn begin_session(&mut self) -> Result<(), PlatformError> {
        if self.module_index.is_none() {
            return Err(PlatformError::Audio(
                "虚拟源未创建，先调用 create()".into(),
            ));
        }
        if self.previous_default_source.is_none() {
            self.previous_default_source = Some(current_default_source()?);
        }
        pactl(&["set-default-source", MONITOR_NAME])?;
        Ok(())
    }

    /// 语音会话结束：恢复原默认源（真实麦克风）。
    /// 抬起语音键后立即调用，把全局影响窗口压到会话时长。
    pub fn end_session(&mut self) -> Result<(), PlatformError> {
        if let Some(prev) = self.previous_default_source.take() {
            if !prev.is_empty() {
                pactl(&["set-default-source", &prev])?;
            }
        }
        Ok(())
    }

    /// 当前是否处于会话中（默认源指向虚拟 monitor）。
    pub fn in_session(&self) -> bool {
        self.previous_default_source.is_some()
    }

    /// 销毁虚拟源。未清理则 Drop 兜底。
    pub fn destroy(&mut self) -> Result<(), PlatformError> {
        self.end_session()?;
        if let Some(index) = self.module_index.take() {
            pactl(&["unload-module", &index.to_string()])?;
        }
        Ok(())
    }
}

impl Drop for VirtualMic {
    fn drop(&mut self) {
        let _ = self.destroy();
    }
}

/// 查询当前默认源名（pactl info 解析）。
pub fn current_default_source() -> Result<String, PlatformError> {
    let info = pactl(&["info"])?;
    for line in info.lines() {
        if let Some(name) = line.strip_prefix("Default Source: ") {
            return Ok(name.trim().to_string());
        }
    }
    Err(PlatformError::Audio("pactl info 中未找到 Default Source".into()))
}

/// PCM 写入接口：把 ATVV 解码后的音频泵进虚拟源。
///
/// 阶段 3 实现（cpal 打开 `SINK_NAME` 播放端，16k mono s16le）；
/// Windows 版的 WASAPI 排空/设备失效自愈在此问题域不存在——
/// PipeWire 的 null-sink 是常驻软件端点，不会中途失效。
pub trait PcmSink {
    type Error;

    /// 打开指向虚拟 sink 的播放流。
    fn open(&mut self) -> Result<(), Self::Error>;
    /// 追加一帧 PCM（s16le，16kHz mono）。
    fn write(&mut self, samples: &[u8]) -> Result<(), Self::Error>;
    /// 排空并关闭。
    fn close(&mut self) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pcm_format_is_atvv_native() {
        // ATVV 协议与 wowtype 录音流都是 16k mono，任何一端变了这里必须改。
        assert_eq!(PCM_SAMPLE_RATE, 16_000);
        assert_eq!(PCM_CHANNELS, 1);
    }

    #[test]
    fn naming_invariants() {
        assert_eq!(MONITOR_NAME, &format!("{SINK_NAME}.monitor"));
    }
}
