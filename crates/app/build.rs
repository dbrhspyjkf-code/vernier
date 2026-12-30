//! 将 vernier.ico 作为 Windows 图标资源 (ID 1) 与版本信息嵌入 exe。
//! GPUI 0.3 在 Windows 上通过 LoadImageW(GetModuleHandleW, 1, IMAGE_ICON) 加载窗口/任务栏图标，
//! 因此 exe 内存在该资源即可让窗口、任务栏与资源管理器一致显示应用图标。

fn main() {
    println!("cargo:rerun-if-changed=vernier.rc");
    println!("cargo:rerun-if-changed=assets/vernier.ico");
    #[cfg(target_os = "windows")]
    {
        let out_dir = std::env::var("OUT_DIR").unwrap_or_default();
        if out_dir.is_empty() {
            return;
        }
        let obj = format!("{out_dir}\\vernier_res.o");
        let windres = std::env::var("WINDRES").unwrap_or_else(|_| "windres".to_string());
        let status = std::process::Command::new(&windres)
            .args(["-i", "vernier.rc", "-O", "coff", "-o", &obj])
            .status();
        match status {
            Ok(s) if s.success() => println!("cargo:rustc-link-arg-bins={obj}"),
            Ok(_) => println!("cargo:warning=windres 编译 vernier.rc 失败，exe 将不带图标资源"),
            Err(e) => println!("cargo:warning=未找到 windres（{e}），exe 将不带图标资源；可安装 MinGW/binutils 以嵌入图标"),
        }
    }
}
