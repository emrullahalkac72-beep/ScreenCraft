use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    embed_windows_resources();
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_OS");
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_ARCH");
    println!("cargo:rerun-if-env-changed=PDFIUM_DLL_PATH");

    // PDFium is a runtime dependency only on Windows. Fetch the official x64
    // binary during the build and place it beside the produced executable.
    if env::var("CARGO_CFG_TARGET_OS").ok().as_deref() != Some("windows")
        || env::var("CARGO_CFG_TARGET_ARCH").ok().as_deref() != Some("x86_64")
    {
        return;
    }

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is not set"));
    let target_dir = out_dir
        .ancestors()
        .nth(3)
        .expect("Could not determine Cargo target directory");
    let destination = target_dir.join("pdfium.dll");

    if let Some(source) = env::var_os("PDFIUM_DLL_PATH") {
        let source = PathBuf::from(source);
        if source.is_file() {
            fs::copy(&source, &destination).unwrap_or_else(|e| {
                panic!("Could not copy PDFium from {}: {e}", source.display())
            });
            println!("cargo:warning=PDFium copied from {}", source.display());
            return;
        }
    }

    if destination.is_file() {
        return;
    }

    let script = r#"
$ErrorActionPreference = 'Stop'
$url = 'https://github.com/bblanchon/pdfium-binaries/releases/latest/download/pdfium-win-x64.tgz'
$archive = Join-Path $env:TEMP 'screencraft-pdfium-win-x64.tgz'
$extract = Join-Path $env:TEMP 'screencraft-pdfium-win-x64'
Invoke-WebRequest -Uri $url -OutFile $archive
if (Test-Path $extract) { Remove-Item $extract -Recurse -Force }
New-Item -ItemType Directory -Path $extract | Out-Null
 tar.exe -xzf $archive -C $extract
$dll = Get-ChildItem -Path $extract -Filter 'pdfium.dll' -Recurse | Select-Object -First 1
if (-not $dll) { throw 'Downloaded archive does not contain pdfium.dll' }
Copy-Item $dll.FullName $env:PDFIUM_DEST -Force
Remove-Item $archive -Force
Remove-Item $extract -Recurse -Force
"PDFium copied to $env:PDFIUM_DEST"
"#;

    let status = Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script])
        .env("PDFIUM_DEST", &destination)
        .status();

    match status {
        Ok(status) if status.success() && destination.is_file() => {
            println!("cargo:warning=Official PDFium x64 DLL installed beside the executable.");
        }
        Ok(status) => {
            println!("cargo:warning=PDFium download failed (PowerShell exit: {status}). PDF features will require pdfium.dll beside the executable.");
        }
        Err(error) => {
            println!("cargo:warning=Could not start PowerShell to download PDFium: {error}. PDF features will require pdfium.dll beside the executable.");
        }
    }
}

/// EXE simgesi ve dosya bilgileri: harici araç / bağımlılık gerektirmeden bir .res dosyası
/// üretilip bağlayıcıya verilir.
fn embed_windows_resources() {
    println!("cargo:rerun-if-changed=ScreenCraft.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").ok().as_deref() != Some("windows") {
        return;
    }
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is not set"));
    let ico = fs::read("ScreenCraft.ico").expect("ScreenCraft.ico okunamadı");
    let res = out_dir.join("screencraft.res");
    fs::write(&res, build_res(&ico)).expect("kaynak dosyası yazılamadı");

    if env::var("CARGO_CFG_TARGET_ENV").ok().as_deref() == Some("msvc") {
        println!("cargo:rustc-link-arg-bins={}", res.display());
        return;
    }
    // GNU araç zinciri .res dosyasını doğrudan bağlayamaz: windres ile nesneye çevrilir.
    let obj = out_dir.join("screencraft_res.o");
    let done = Command::new("windres")
        .args(["-J", "res", "-O", "coff", "-i"])
        .arg(&res)
        .arg("-o")
        .arg(&obj)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if done {
        println!("cargo:rustc-link-arg-bins={}", obj.display());
    } else {
        println!("cargo:warning=windres bulunamadı; EXE simgesi eklenemedi.");
    }
}

fn u16le(v: &mut Vec<u8>, x: u16) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn u32le(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn align4(v: &mut Vec<u8>) {
    while v.len() % 4 != 0 {
        v.push(0);
    }
}

fn res_entry(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    u32le(out, data.len() as u32);
    u32le(out, 32); // başlık boyutu
    for x in [0xFFFF, kind, 0xFFFF, id] {
        u16le(out, x);
    }
    u32le(out, 0); // veri sürümü
    u16le(out, 0x1030); // bellek bayrakları
    u16le(out, 0x041F); // dil: Türkçe
    u32le(out, 0);
    u32le(out, 0);
    out.extend_from_slice(data);
    align4(out);
}

fn build_res(ico: &[u8]) -> Vec<u8> {
    // .res dosyaları boş bir kayıtla başlar
    let mut out = Vec::new();
    u32le(&mut out, 0);
    u32le(&mut out, 32);
    for x in [0xFFFF, 0, 0xFFFF, 0] {
        u16le(&mut out, x);
    }
    out.extend_from_slice(&[0; 16]);

    let count = u16::from_le_bytes([ico[4], ico[5]]);
    let mut group = Vec::new();
    for x in [0, 1, count] {
        u16le(&mut group, x);
    }
    for i in 0..count as usize {
        let e = &ico[6 + i * 16..22 + i * 16];
        let size = u32::from_le_bytes([e[8], e[9], e[10], e[11]]) as usize;
        let offset = u32::from_le_bytes([e[12], e[13], e[14], e[15]]) as usize;
        let id = i as u16 + 1;
        res_entry(&mut out, 3, id, &ico[offset..offset + size]); // RT_ICON
        group.extend_from_slice(&e[..12]);
        u16le(&mut group, id);
    }
    res_entry(&mut out, 14, 1, &group); // RT_GROUP_ICON
    res_entry(&mut out, 16, 1, &version_info()); // RT_VERSION
    out
}

/// VERSIONINFO ağacının tek düğümü.
fn version_node(key: &str, text: bool, value: &[u8], value_len: u16, children: &[Vec<u8>]) -> Vec<u8> {
    let mut v = Vec::new();
    u16le(&mut v, 0); // toplam uzunluk sonradan yazılır
    u16le(&mut v, value_len);
    u16le(&mut v, text as u16);
    for c in key.encode_utf16().chain([0]) {
        u16le(&mut v, c);
    }
    align4(&mut v);
    v.extend_from_slice(value);
    for child in children {
        align4(&mut v);
        v.extend_from_slice(child);
    }
    let len = v.len() as u16;
    v[..2].copy_from_slice(&len.to_le_bytes());
    v
}

fn version_info() -> Vec<u8> {
    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "1.0.0".into());
    let mut n = version.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    let (a, b, c) = (
        n.next().unwrap_or(0),
        n.next().unwrap_or(0),
        n.next().unwrap_or(0),
    );
    let mut fixed = Vec::new();
    for x in [
        0xFEEF_04BD,
        0x0001_0000,
        (a << 16) | b,
        c << 16,
        (a << 16) | b,
        c << 16,
        0x3F,
        0,
        0x0004_0004, // VOS_NT_WINDOWS32
        1,           // VFT_APP
        0,
        0,
        0,
    ] {
        u32le(&mut fixed, x);
    }
    let strings: Vec<Vec<u8>> = [
        ("CompanyName", "Emrullah ALKAÇ"),
        ("FileDescription", "ScreenCraft"),
        ("FileVersion", version.as_str()),
        ("InternalName", "ScreenCraft"),
        ("LegalCopyright", "© Emrullah ALKAÇ"),
        ("OriginalFilename", "ScreenCraft.exe"),
        ("ProductName", "ScreenCraft"),
        ("ProductVersion", version.as_str()),
    ]
    .iter()
    .map(|(k, val)| {
        let mut bytes = Vec::new();
        for c in val.encode_utf16().chain([0]) {
            u16le(&mut bytes, c);
        }
        let chars = (bytes.len() / 2) as u16;
        version_node(k, true, &bytes, chars, &[])
    })
    .collect();
    let table = version_node("041F04B0", true, &[], 0, &strings);
    let string_info = version_node("StringFileInfo", true, &[], 0, &[table]);
    let translation = version_node("Translation", false, &[0x1F, 0x04, 0xB0, 0x04], 4, &[]);
    let var_info = version_node("VarFileInfo", true, &[], 0, &[translation]);
    version_node(
        "VS_VERSION_INFO",
        false,
        &fixed,
        fixed.len() as u16,
        &[string_info, var_info],
    )
}
