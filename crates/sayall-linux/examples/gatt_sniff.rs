//! GATT 特征抓包：单连接 StartNotify + PropertiesChanged 信号流。
//!
//! 实测教训（2026-12-02）：
//! 1. BlueZ 通知会话绑定调用方 D-Bus 连接生命周期——busctl call 一退出
//!    会话即注销，抓包与正式实现都必须单连接内完成。
//! 2. 本机 BlueZ 对目标特征不支持 AcquireNotify（UnknownMethod），
//!    只能走 D-Bus 信号；无数据时迭代器阻塞，用外部 timeout 兜底。
//! 3. stdout 行缓冲，外部超时杀进程不丢已打印数据。
//!
//! 用法：timeout N cargo run -p sayall-linux --example gatt_sniff -- <特征D-Bus路径> [秒]

use std::collections::HashMap;
use std::time::Duration;
use zbus::zvariant::{OwnedValue, Value};

fn main() -> zbus::Result<()> {
    let mut args = std::env::args().skip(1);
    let char_path = args.next().unwrap_or_else(|| usage("缺少特征路径"));
    let secs: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(45);

    // 持有连接到进程结束，否则会话被注销。
    let conn = zbus::blocking::Connection::system()?;

    conn.call_method(
        Some("org.bluez"),
        char_path.as_str(),
        Some("org.bluez.GattCharacteristic1"),
        "StartNotify",
        &(),
    )?;
    println!("订阅成功，监听 {secs}s —— 请操作设备……");

    let sender: zbus::names::BusName<'_> = "org.bluez".try_into()?;
    let iface: zbus::names::InterfaceName<'_> = "org.freedesktop.DBus.Properties".try_into()?;
    let member: zbus::names::MemberName<'_> = "PropertiesChanged".try_into()?;
    let path: zbus::zvariant::ObjectPath<'_> = char_path.as_str().try_into()?;
    let match_rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(sender)?
        .interface(iface)?
        .member(member)?
        .path(path)?
        .build();

    let iter = zbus::blocking::MessageIterator::for_match_rule(match_rule, &conn, None)?;

    let deadline = std::time::Instant::now() + Duration::from_secs(secs);
    let mut count = 0u64;
    let mut total = 0usize;
    for msg in iter.flatten() {
        let payload: Result<(String, HashMap<String, OwnedValue>, Vec<String>), _> =
            msg.body().deserialize();
        let Ok((_, changed, _)) = payload else {
            continue;
        };
        if let Some(v) = changed.get("Value") {
            let bytes: Vec<u8> = match &**v {
                Value::Array(a) => a
                    .iter()
                    .map(|e| match e {
                        Value::U8(b) => *b,
                        _ => 0,
                    })
                    .collect(),
                _ => Vec::new(),
            };
            count += 1;
            total += bytes.len();
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() % 100_000)
                .unwrap_or(0);
            println!("[{count:>4} @{ts:>5}ms] {}B: {:02X?}", bytes.len(), bytes);
        }
        if std::time::Instant::now() >= deadline {
            break;
        }
    }
    println!("监听结束：{count} 包 / {total} 字节。");
    Ok(())
}

fn usage(msg: &str) -> ! {
    eprintln!("{msg}\n用法: gatt_sniff <特征D-Bus路径> [秒]");
    std::process::exit(2)
}
