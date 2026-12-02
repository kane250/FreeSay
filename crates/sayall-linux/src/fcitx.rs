//! fcitx5 输入法状态查询。
//!
//! wowtype 的语音键仅在中文输入法激活态生效（英文键盘态静默）；
//! 语音触发前必须做此前置检查——对应 Windows 版「豆包必须是当前
//! 输入法」的检测逻辑。走 D-Bus 直调 `org.fcitx.Fcitx5`：
//! fcitx5-remote 在部分环境不可用，D-Bus 路径已实证稳定。

use crate::PlatformError;

const FCITX_SERVICE: &str = "org.fcitx.Fcitx5";
const CONTROLLER_PATH: &str = "/controller";
const CONTROLLER_IFACE: &str = "org.fcitx.Fcitx.Controller1";

/// 当前输入法名：
/// - `Some("wowtype")` 等：焦点上下文激活的输入法；
/// - `None`：无激活输入上下文（焦点不在文本框）。
pub fn current_input_method() -> Result<Option<String>, PlatformError> {
    let conn = zbus::blocking::Connection::session()
        .map_err(|e| PlatformError::Fcitx(e.to_string()))?;
    let name: String = conn
        .call_method(
            Some(FCITX_SERVICE),
            CONTROLLER_PATH,
            Some(CONTROLLER_IFACE),
            "CurrentInputMethod",
            &(),
        )
        .and_then(|r| r.body().deserialize())
        .map_err(|e| PlatformError::Fcitx(e.to_string()))?;
    Ok(if name.is_empty() { None } else { Some(name) })
}

/// 语音就绪检查：wowtype 必须处于激活态。
/// 失败信息直接面向用户展示（说明切换动作或焦点动作）。
pub fn ensure_voice_ready() -> Result<(), PlatformError> {
    match current_input_method()? {
        Some(n) if n == "wowtype" => Ok(()),
        Some(n) => Err(PlatformError::Fcitx(format!(
            "当前输入法是「{n}」，语音需要先切到 wowtype（如 Ctrl+Space）"
        ))),
        None => Err(PlatformError::Fcitx(
            "当前没有激活的文本输入焦点，请先点选一个输入框".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    // fcitx5 D-Bus 依赖运行环境，不在单测中调用；
    // 该路径由 examples/fcitx_status.rs 实机验证。
    fn interface_names_stable() {
        assert_eq!(super::FCITX_SERVICE, "org.fcitx.Fcitx5");
        assert_eq!(super::CONTROLLER_IFACE, "org.fcitx.Fcitx.Controller1");
    }
}
