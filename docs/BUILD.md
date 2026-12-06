# Derleme ve Paketleme

## Gereksinimler

| Araç | Sürüm / not |
|---|---|
| Windows | 10 veya 11, x64 |
| Rust | stable (`rustup default stable`) |
| C++ araç zinciri | Visual Studio 2022 C++ Build Tools + Windows SDK |
| FFmpeg | `ffmpeg.exe` ve `ffprobe.exe` `PATH` içinde (çalışma zamanı) |
| PowerShell | `build.rs` PDFium indirmesi için (Windows'ta hazır) |
| `tar.exe` | Windows 10 1803+ ile gelir; PDFium arşivini açar |

Linux/macOS üzerinde derleme denenebilir ancak WASAPI, pencere yakalama, şeffaf katman ve Windows aygıt sorguları nedeniyle ürünün tamamı desteklenmez.

## Geliştirme derlemesi

```powershell
cargo build
cargo run
```

İlk derleme bağımlılıkları indirdiği için uzun sürebilir. `rust-toolchain.toml` stable kanalı ve `rustfmt`/`clippy` bileşenlerini seçer.

## Sürüm derlemesi

```powershell
cargo build --release
```

Çıktı: `target\release\ScreenCraft.exe`

`Cargo.toml` sürüm profili:

- `opt-level = 3`
- `lto = "thin"`
- `codegen-units = 1`
- `strip = true`

## PDFium

`build.rs`, Windows x64 hedefinde şu sırayı izler:

1. `PDFIUM_DLL_PATH` ortam değişkeni geçerli bir dosyaysa onu kopyalar.
2. Hedef klasörde `pdfium.dll` zaten varsa dokunmaz.
3. Aksi halde `https://github.com/bblanchon/pdfium-binaries/releases/latest/download/pdfium-win-x64.tgz` adresinden indirir, `tar.exe` ile açar ve DLL'i `target\<profil>\pdfium.dll` yanına kopyalar.

Çevrimdışı derleme veya özel DLL:

```powershell
.\tools\prepare-pdfium.ps1
# veya
$env:PDFIUM_DLL_PATH = "C:\pdfium\pdfium.dll"
cargo build --release
```

> `pdfium.dll` çalışma anında EXE'nin yanında aranır. Release ZIP'inde EXE ile birlikte paketlenir. Visual C++ Redistributable x64 eksikse PDFium yüklenemez (Windows hata kodu 126).

## Simge ve sürüm bilgisi

`build.rs` harici bir kaynak derleyiciye ihtiyaç duymadan `ScreenCraft.ico` ve VERSIONINFO kaynağını üretir.

- MSVC araç zincirinde `.res` doğrudan bağlayıcıya verilir.
- GNU araç zincirinde `windres` varsa `.o` dosyasına çevrilir; yoksa simge eklenmez ve uyarı verilir.

Sürüm numarası `Cargo.toml` içindeki `version` alanından gelir.

## Testler

```powershell
cargo test
```

Donanım, ekran, kamera veya FFmpeg gerektiren senaryolar otomatik testlere dahil değildir; [KULLANIM_KILAVUZU.md](../KULLANIM_KILAVUZU.md) içindeki kontrol listeleriyle manuel doğrulanır.

## GitHub Actions

| İş akışı | Tetikleme | Yaptığı |
|---|---|---|
| `.github/workflows/ci.yml` | push, pull request, manuel | Windows'ta `cargo build --locked` + `cargo test --locked`. |
| `.github/workflows/release.yml` | `v*` etiketi veya manuel | Sürüm derlemesi, PDFium + EXE + kılavuz ZIP'i, GitHub Release'e yükleme. |

Yerel paketleme:

```powershell
cargo build --release
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target\release\ScreenCraft.exe dist\
Copy-Item target\release\pdfium.dll dist\
Copy-Item README.md,KULLANIM_KILAVUZU.md dist\
Compress-Archive -Path dist\* -DestinationPath ScreenCraft-v1.0.34-win64.zip -Force
```

## Sık karşılaşılan derleme sorunları

| Belirti | Çözüm |
|---|---|
| `link.exe not found` | Visual Studio C++ Build Tools ve Windows SDK kurun; `rustup` MSVC araç zincirini kullanın. |
| `pdfium.dll` indirilemiyor | Ağ/proxy ayarını kontrol edin, `tools/prepare-pdfium.ps1` çalıştırın veya `PDFIUM_DLL_PATH` verin. |
| `windres bulunamadı` uyarısı | MSVC kullanın veya MinGW `windres` aracını `PATH`'e ekleyin; uyarı derlemeyi durdurmaz. |
| Derleme çok uzun sürüyor | İlk derleme normaldir; sonraki derlemelerde `sccache` kullanabilirsiniz. |
| Çalışma anında `ffmpeg bulunamadı` | FFmpeg `bin` klasörünü `PATH`'e ekleyip uygulamayı yeniden başlatın. |
