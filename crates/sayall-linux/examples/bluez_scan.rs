//! 实机验证：BlueZ 设备清单（连接页 scan_paired_remotes 的数据源）。
//! 运行：cargo run -p sayall-linux --example bluez_scan

fn main() {
    let devices = match sayall_linux::bluez::list_devices() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("失败: {e}");
            std::process::exit(1);
        }
    };
    println!("BlueZ 远程设备共 {} 个：", devices.len());
    for d in &devices {
        println!(
            "  {}  name={:?} paired={} connected={} services={} battery={:?} modalias={:?}",
            d.address, d.name, d.paired, d.connected, d.services_resolved, d.battery, d.modalias
        );
    }
    let paired: Vec<_> = devices.iter().filter(|d| d.paired).collect();
    println!("已配对 {} 个（连接页扫描将返回这些）：", paired.len());
    for d in &paired {
        println!("  → {}", if d.name.is_empty() { &d.address } else { &d.name });
    }
}
