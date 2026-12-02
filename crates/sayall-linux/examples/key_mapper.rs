//! FreeSay 按键映射真机闭环原型（阶段 3 验收件）：
//! BA-05 按键 → evdev 捕获 → 映射表 → ydotool 注入。
//!
//! 演示映射（直观且零破坏）：
//!   304(OK) → 字母 a    305(返回) → 字母 b    307 → 字母 c
//! 回环防护由 sayall-linux::evdev_input 内建（排除 ydotoold 虚拟设备），
//! 注入的键不会被本进程再次捕获。
//!
//! 用法：timeout N cargo run -p sayall-linux --example key_mapper -- [MAC] [秒=75]

use sayall_linux::evdev_input::{find_remote_devices, RemoteKeyEvent};
use sayall_linux::ydotool::{key_down, key_up};

/// (BA-05 键码, 注入键码, 说明)
const MAP: &[(u16, u16, &str)] = &[
    (304, 30, "OK→a"),
    (305, 48, "返回→b"),
    (307, 46, "W→c"),
];

fn mapped(code: u16) -> Option<u16> {
    MAP.iter().find(|(k, _, _)| *k == code).map(|(_, v, _)| *v)
}

fn main() {
    let mac = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "D5:B6:8B:FC:D4:C2".into());
    let secs: u64 = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(75);

    let devices = match find_remote_devices(Some(&mac), None) {
        Ok(v) if !v.is_empty() => v,
        Ok(_) => {
            eprintln!("未找到设备 {mac}");
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("打开设备失败: {e}");
            std::process::exit(1);
        }
    };

    let (tx, rx) = std::sync::mpsc::channel::<(String, RemoteKeyEvent)>();
    println!(
        "映射器启动（{} 个节点，{}s）—— 在任意文本框按遥控器：OK=a 返回=b W=c",
        devices.len(),
        secs
    );
    for d in devices {
        let tx = tx.clone();
        let node = d.name.clone();
        std::thread::spawn(move || {
            let mut d = d;
            while let Ok(ev) = d.next_key_event() {
                let _ = tx.send((node.clone(), ev));
            }
        });
    }

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    let mut fired = 0u64;
    while std::time::Instant::now() < deadline {
        match rx.recv_timeout(std::time::Duration::from_millis(500)) {
            Ok((node, ev)) => {
                if let Some(target) = mapped(ev.code) {
                    let r = if ev.down { key_down(target) } else { key_up(target) };
                    if ev.down {
                        fired += 1;
                    }
                    println!(
                        "  {:>28} code={} {} → 注入 {} ({}) {}",
                        node,
                        ev.code,
                        if ev.down { "↓" } else { "↑" },
                        target,
                        MAP.iter().find(|(k, _, _)| *k == ev.code).unwrap().2,
                        if r.is_ok() { "OK" } else { "失败" }
                    );
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    println!("映射器结束，共触发 {fired} 次注入。");
}
