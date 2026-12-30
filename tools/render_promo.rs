//! 用无头浏览器把 promo/generator/ 下的页面截成 PNG：
//!   social.html      -> promo/out/social-preview.png  1280 x 640，GitHub 社交预览图，
//!                       有变化时到仓库 Settings -> Social preview 手动上传
//!   portfolio.html   -> promo/out/portfolio.png       1080 x 1080，求职主页（Boss 直聘、猎聘、脉脉）
//!                       作品集的方图，多以小缩略图出现
//!   group-chat.html  -> docs/screenshots/group-chat.png  1280 x 640，README 配图：群聊总结
//!   export.html      -> docs/screenshots/export.png      1280 x 640，README 配图：导出
//!
//! promo/out/ 里的图手动上传，不入库；docs/screenshots/ 里的图 README 要用，入库。
//! Windows 用系统自带的 Edge；macOS 用已安装的 Edge 或 Chrome。页面字体按 Windows 选的，
//! macOS 上会落到系统替代字体，出图与 Windows 版不完全一致。

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Page {
    html: &'static str,
    /// 输出路径，相对仓库根。
    out: &'static str,
    width: u32,
    height: u32,
    max_bytes: u64,
}

const PAGES: &[Page] = &[
    // GitHub 的上限是 1 MB。
    Page { html: "social.html", out: "promo/out/social-preview.png", width: 1280, height: 640, max_bytes: 1_000_000 },
    Page { html: "portfolio.html", out: "promo/out/portfolio.png", width: 1080, height: 1080, max_bytes: 2_000_000 },
    Page { html: "group-chat.html", out: "docs/screenshots/group-chat.png", width: 1280, height: 640, max_bytes: 1_000_000 },
    Page { html: "export.html", out: "docs/screenshots/export.png", width: 1280, height: 640, max_bytes: 1_000_000 },
];

pub fn run() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("无法定位仓库根")?;
    let browser = find_browser()?;
    println!("浏览器：{}", browser.display());
    for page in PAGES {
        render(&browser, root, page)?;
    }
    Ok(())
}

#[cfg(windows)]
fn find_browser() -> Result<PathBuf, String> {
    ["ProgramFiles(x86)", "ProgramFiles"]
        .iter()
        .filter_map(std::env::var_os)
        .map(|root| PathBuf::from(root).join(r"Microsoft\Edge\Application\msedge.exe"))
        .find(|p| p.is_file())
        .ok_or_else(|| "找不到 Microsoft Edge".into())
}

#[cfg(target_os = "macos")]
fn find_browser() -> Result<PathBuf, String> {
    [
        "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    ]
    .iter()
    .map(PathBuf::from)
    .find(|p| p.is_file())
    .ok_or_else(|| "在 /Applications 里找不到 Microsoft Edge 或 Google Chrome".into())
}

fn render(browser: &Path, root: &Path, page: &Page) -> Result<(), String> {
    let output = root.join(page.out);
    if let Some(dir) = output.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("无法创建 {}: {e}", dir.display()))?;
    }
    // 先删旧图，免得浏览器没出图时把旧图当成新图。
    if output.exists() {
        fs::remove_file(&output).map_err(|e| format!("无法删除 {}: {e}", output.display()))?;
    }

    // 用独立的浏览器配置目录，不影响正在运行的浏览器。
    let profile = std::env::temp_dir().join("docs-generator-browser");
    let result = Command::new(browser)
        .args(["--headless=new", "--disable-gpu", "--hide-scrollbars", "--allow-file-access-from-files"])
        .args(["--no-first-run", "--force-device-scale-factor=1"])
        // 截图前留时间加载图片和字体。
        .arg("--virtual-time-budget=5000")
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(format!("--window-size={},{}", page.width, page.height))
        .arg(format!("--screenshot={}", output.display()))
        .arg(file_url(&root.join("promo").join("generator").join(page.html)))
        .output()
        .map_err(|e| format!("无法启动浏览器: {e}"))?;

    let name = page.out;
    if !output.is_file() {
        let log = String::from_utf8_lossy(&result.stderr);
        return Err(format!("浏览器没有写出 {name}（{}）\n{}", result.status, log.trim()));
    }
    let (width, height) = png_size(&output)?;
    if (width, height) != (page.width, page.height) {
        return Err(format!("{name} 是 {width} x {height}，应为 {} x {}", page.width, page.height));
    }
    let bytes = fs::metadata(&output).map_err(|e| format!("无法读取 {name}: {e}"))?.len();
    if bytes > page.max_bytes {
        return Err(format!("{name} 有 {bytes} 字节，超过上限 {}", page.max_bytes));
    }
    println!("  {name}  {width} x {height}  {bytes} 字节");
    Ok(())
}

/// 绝对路径转 file:// URL；字母数字和少数安全字符以外的字节都做百分号编码。
fn file_url(path: &Path) -> String {
    let path = path.to_string_lossy().replace('\\', "/");
    let mut url = String::from("file://");
    if !path.starts_with('/') {
        url.push('/'); // Windows 盘符：file:///C:/…
    }
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"/:-_.~".contains(&b) {
            url.push(b as char);
        } else {
            url.push_str(&format!("%{b:02X}"));
        }
    }
    url
}

/// 从 PNG 文件头的 IHDR 读宽高。
fn png_size(path: &Path) -> Result<(u32, u32), String> {
    let mut head = [0u8; 24];
    File::open(path)
        .and_then(|mut f| f.read_exact(&mut head))
        .map_err(|e| format!("无法读取 {}: {e}", path.display()))?;
    if !head.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(format!("{} 不是 PNG", path.display()));
    }
    let be = |i: usize| u32::from_be_bytes([head[i], head[i + 1], head[i + 2], head[i + 3]]);
    Ok((be(16), be(20)))
}
