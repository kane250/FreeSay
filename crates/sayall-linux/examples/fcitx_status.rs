//! 实机验证：fcitx5 D-Bus 状态查询。
//! 运行：cargo run -p sayall-linux --example fcitx_status

fn main() {
    match sayall_linux::fcitx::current_input_method() {
        Ok(Some(name)) => {
            println!("当前输入法: {name}");
            println!(
                "语音就绪: {}",
                if name == "wowtype" { "是" } else { "否（需切到 wowtype）" }
            );
        }
        Ok(None) => println!("无激活输入上下文（焦点不在文本框）"),
        Err(e) => {
            eprintln!("失败: {e}");
            std::process::exit(1);
        }
    }
}
