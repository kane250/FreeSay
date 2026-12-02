//! 实机验证：虚拟麦克风源全生命周期。
//! create → begin_session（切默认源）→ 观察 → end_session（恢复）→ destroy。
//! 运行：cargo run -p sayall-linux --example virtual_mic -- [会话毫秒]

fn main() {
    let hold_ms: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1500);

    let mut mic = sayall_linux::audio::VirtualMic::default();
    if let Err(e) = mic.create() {
        eprintln!("创建虚拟源失败: {e}");
        std::process::exit(1);
    }
    println!("虚拟源已创建");
    println!("原默认源: {}", sayall_linux::audio::current_default_source().unwrap_or_default());

    if let Err(e) = mic.begin_session() {
        eprintln!("进入会话失败: {e}");
        std::process::exit(1);
    }
    println!(
        "会话中默认源: {}（应为 {}）",
        sayall_linux::audio::current_default_source().unwrap_or_default(),
        sayall_linux::audio::MONITOR_NAME
    );

    std::thread::sleep(std::time::Duration::from_millis(hold_ms));

    if let Err(e) = mic.end_session() {
        eprintln!("结束会话失败: {e}");
        std::process::exit(1);
    }
    println!(
        "会话结束默认源: {}（应已恢复）",
        sayall_linux::audio::current_default_source().unwrap_or_default()
    );
    if let Err(e) = mic.destroy() {
        eprintln!("销毁失败: {e}");
        std::process::exit(1);
    }
    println!("虚拟源已销毁，生命周期闭环 OK");
}
