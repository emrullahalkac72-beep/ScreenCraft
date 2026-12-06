# Geliştirici araçları

Bu klasör, uygulamanın üretiminde kullanılan yardımcı betikleri içerir. Çalışma zamanında gerekmez.

## `prepare-pdfium.ps1`

Resmî `pdfium-binaries` sürümünden Windows x64 `pdfium.dll` dosyasını indirir ve proje köküne kopyalar. `build.rs` otomatik indiremediğinde kullanın.

```powershell
.\tools\prepare-pdfium.ps1
```

## `make_icons.py` + `icon_lib.py`

`assets/aptoza_icons.ttf` ikon yazı tipini yeniden üretir. Glifler 1000×1000 tasarım uzayında çizilir, `opencv` ile konturlara çevrilir ve `fontTools` ile TrueType fontuna yazılır. Unicode özel kullanım alanı `U+F0000`'den başlar.

```powershell
python -m pip install -r tools/requirements.txt

python tools/make_icons.py assets/aptoza_icons.ttf tools/codes.json
```

`codes.json`, ikon adı → Unicode kod noktası eşlemesini üretir. `src/icons.rs` fontu `include_bytes!` ile gömer; yeni bir ikon eklediğinizde `src/app.rs` içindeki `ic(...)` çağrılarında kod noktasını kullanın.

> Betik, çizim alanı olarak `assets/app-icon` ve `assets/acik_yesil` / `assets/canli_yesil` görsellerini referans almaz; ikonlar tamamen vektörel olarak çizilir.

## Dağıtım paketi

GitHub Actions `release.yml` iş akışı EXE, `pdfium.dll` ve belgeleri ZIP'ler. Yerel paketleme adımları için [docs/BUILD.md](../docs/BUILD.md) dosyasına bakın.
