//! 发布工具，三个子命令各管一件事：
//!   build-core    从 src/ 编译分发二进制，按平台落到 plugin/windows/core.exe 或 plugin/macos/core
//!   src-zip       把 src/ 打包成 AES-256 加密的源码档，外层看不到文件名（放在仓库根的 source）
//!   render-promo  把 promo/generator/ 的页面截成宣传图，写到 promo/out/ 和 docs/screenshots/（需要 Edge，macOS 上也可用 Chrome）
//!
//! 用法（在仓库根）：
//!   cargo run --release --manifest-path tools/Cargo.toml -- build-core
//!   cargo run --release --manifest-path tools/Cargo.toml -- src-zip --src src --out source
//!   cargo run --release --manifest-path tools/Cargo.toml -- render-promo

mod build_core;
mod render_promo;
mod src_zip;

use std::process::ExitCode;

const USAGE: &str = "用法：tools build-core | tools src-zip --src <源目录> --out <输出 zip> | tools render-promo";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("build-core") if args.len() == 1 => build_core::run(),
        Some("render-promo") if args.len() == 1 => render_promo::run(),
        Some("src-zip") => src_zip::run(&args[1..]),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("错误：{msg}");
            ExitCode::from(2)
        }
    }
}
