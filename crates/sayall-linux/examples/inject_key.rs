//! 实机验证：ydotool 按键注入闭环。
//! 默认注入右 Alt（wowtype 语音键）：down → 保持 → up。
//! 参数：[键码] [保持毫秒]，如 `--example inject_key -- 100 600`。
//! 前置：ydotoold 服务已启动；焦点在文本框且 IM=wowtype 时会触发语音。

fn main() {
    let mut args = std::env::args().skip(1);
    let code: u16 = args
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(sayall_linux::ydotool::key::KEY_RIGHTALT);
    let hold_ms: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(600);

    println!("注入键码 {code}（down → {hold_ms}ms → up）……");
    let mut ptt = sayall_linux::ydotool::PttKey::new(code);
    if let Err(e) = ptt.press() {
        eprintln!("按下失败: {e}");
        std::process::exit(1);
    }
    println!("已按下");
    std::thread::sleep(std::time::Duration::from_millis(hold_ms));
    if let Err(e) = ptt.release() {
        eprintln!("抬起失败: {e}");
        std::process::exit(1);
    }
    println!("已抬起，注入闭环 OK");
}
