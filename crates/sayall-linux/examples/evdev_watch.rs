//! 实机验证：实时监听指定设备的全部按键事件（每个输入节点一线程）。
//! 用法：timeout N cargo run -p sayall-linux --example evdev_watch -- <MAC> [秒=60]

use sayall_linux::evdev_input::{find_remote_devices, RemoteKeyEvent};

fn main() {
    let mac = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("用法: evdev_watch <MAC> [秒]");
        std::process::exit(2);
    });
    let secs: u64 = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(60);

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
    println!("监听 {} 个节点（{}s）—— 请按遥控器按键……", devices.len(), secs);
    for d in devices {
        let tx = tx.clone();
        let node_name = d.name.clone();
        std::thread::spawn(move || {
            let mut d = d;
            while let Ok(ev) = d.next_key_event() {
                let _ = tx.send((node_name.clone(), ev));
            }
        });
    }

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    while std::time::Instant::now() < deadline {
        match rx.recv_timeout(std::time::Duration::from_millis(500)) {
            Ok((node, ev)) => {
                println!(
                    "{}  code={:<3} {:<2}  ({:?})",
                    node,
                    ev.code,
                    if ev.down { "↓" } else { "↑" },
                    ev
                );
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    println!("监听结束。");
}
