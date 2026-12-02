//! 实机验证：枚举输入设备，定位遥控器节点与权限状态。
//! 运行：cargo run -p sayall-linux --example evdev_list

fn main() {
    let (devices, warnings) = match sayall_linux::evdev_input::open_devices() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("失败: {e}");
            std::process::exit(1);
        }
    };
    println!("可打开设备 {} 个：", devices.len());
    for d in &devices {
        println!(
            "  {:?}\n    name={:?} uniq(MAC)={:?} phys={:?}",
            d.path, d.name, d.uniq, d.phys
        );
    }
    for w in warnings {
        eprintln!("警告: {w}");
    }
}
