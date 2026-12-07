<div align="center">
  <img src="docs/images/icon.png" alt="ScreenCraft" width="112" />
[ScreenCraft-Kullanim-Kilavuzu.pdf](https://github.com/user-attachments/files/35965397/ScreenCraft-Kullanim-Kilavuzu.pdf)

  <h1 style="font-weight: 800; color: #333333; font-family: sans-serif;"><span style="color: #FF8C00;">Screen</span>Craft</h1>
  <p><strong>Modern ekran kaydedici, video/ses editörü, çok katmanlı timeline, PDF anlatım ve yapay zekâ stüdyosu.</strong></p>
  <p>
    <a href="https://github.com/emrullahalkac72-beep/ScreenCraft/actions/workflows/ci.yml"><img src="https://github.com/emrullahalkac72-beep/ScreenCraft/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
    <a href="https://github.com/emrullahalkac72-beep/ScreenCraft/releases"><img src="https://img.shields.io/badge/version-1.0.34-2ea043" alt="Sürüm" /></a>
    <a href="https://github.com/emrullahalkac72-beep/ScreenCraft/releases"><img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6?logo=windows" alt="Platform" /></a>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-2021%20edition-CE422B?logo=rust" alt="Rust" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3DA639" alt="Lisans" /></a>
  </p>
</div>

---

**ScreenCraft**, Windows üzerinde çalışan; ekran kaydı, webcam PiP katmanı, mikrofon ve sistem sesi yakalama, canlı çizim, RTMP yayını, çok katmanlı video kurgusu, ses editörü, PDF üzerinden ders anlatımı ve yapay zekâ ile görsel/video üretimini tek bir masaüstü uygulamasında birleştiren bir medya stüdyosudur. Tamamı Rust ve [egui/eframe](https://github.com/emilk/egui) ile geliştirilmiştir; FFmpeg'i harici işlem hattı olarak kullanır.

> **Kısa ad:** Kaydet → kurgula → renklendir → sesi temizle → altyazı ekle → dışa aktar. Hepsi aynı uygulamada.

<p align="center">
  <img width="1919" height="1079" alt="app" src="https://github.com/user-attachments/assets/0ba40c35-ac46-415e-82bc-e889b504334b" />
</p>

<img width="1919" height="1079" alt="Screenshot_7" src="https://github.com/user-attachments/assets/0fa4bcd1-008b-46e2-8922-6522f161c662" />

<img width="1919" height="1079" alt="Screenshot_6" src="https://github.com/user-attachments/assets/5ff05240-b75a-44b5-bf06-e9d8f96bc8b0" />

<img width="1919" height="1079" alt="Screenshot_5" src="https://github.com/user-attachments/assets/af2920b6-5c81-4304-bf22-5ba737d934ef" />

<img width="1919" height="1079" alt="Screenshot_4" src="https://github.com/user-attachments/assets/db463dd5-8956-4fbb-8daa-2b050701feb3" />

<img width="1919" height="1079" alt="Screenshot_3" src="https://github.com/user-attachments/assets/342b532d-4611-4bca-8e18-89db3410bb2c" />

<img width="1919" height="1079" alt="Screenshot_2" src="https://github.com/user-attachments/assets/5e217220-afae-47c3-888b-b98b20828c88" />

<img width="1919" height="1079" alt="Screenshot_1" src="https://github.com/user-attachments/assets/a4e48d64-61f1-4b91-bfe0-534961c23941" />

<img width="1919" height="1079" alt="Screenshot_8" src="https://github.com/user-attachments/assets/6a8733b3-6a94-42d4-9f69-5c6a60b6774f" />


## İçindekiler

- [Özellikler](#özellikler)
- [Hızlı başlangıç](#hızlı-başlangıç)
- [Gereksinimler](#gereksinimler)
- [Kaynaktan derleme](#kaynaktan-derleme)
- [Klavye kısayolları](#klavye-kısayolları)
- [Proje yapısı](#proje-yapısı)
- [Mimari](#mimari)
- [Testler ve CI](#testler-ve-ci)
- [Veriler, gizlilik ve güvenlik](#veriler-gizlilik-ve-güvenlik)
- [Katkı sağlama](#katkı-sağlama)
- [Lisans](#lisans)
- [Geliştirici](#geliştirici)

## Özellikler

| Modül | Öne çıkanlar |
|---|---|
| **Kayıt** | Tam ekran, bölge veya pencere/web sayfası kaydı. Pencere arkada kalsa bile yakalama. 10–60 FPS, CRF 16–28 H.264, sabit kare hızı ve faststart MP4. Mikrofon + WASAPI sistem sesi, senkron karıştırma. Yuvarlak/daire webcam PiP. Şeffaf çizim katmanı, imleç vurgusu, canlı zoom, otomatik imleç takipli zoom, filigran, zamanlanmış kayıt ve F9–F12 global kısayolları. |
| **Canlı yayın** | YouTube, Twitch, Facebook veya özel RTMP/RTMPS sunucusuna eşzamanlı yayın. Kayıt devam ederken yayın koparsa kayıt kesilmez. Çözünürlük ve bitrate seçimi, atlanan kare sayacı. |
| **Düzenleme** | Video kırpma, birleştirme ve biçim dönüştürme (MP4, AVI, MKV, MOV, GIF, WebM, MP3, WAV). Görsellerden efektli video üretme; renk, filtre, dönüşüm ve fade ayarları. |
| **Timeline** | 4 video katmanı (V1–V4), 4 metin (T1–T4) ve 4 şekil/görsel (S1–S4) katmanı. 38 geçiş efekti, mıknatıs, ripple silme, 100 adıma kadar geri al/yinele, otomatik kurtarma, medya kütüphanesi, proxy önizleme ve 4K'ya kadar dışa aktarma. |
| **Renk** | Profesyonel renk paneli: ışık, renk, RGB kanalları, renk dengesi, eğri ön ayarları, 3B LUT (`.cube`, `.3dl`, `.dat`, `.m3d`), hazır görünümler ve canlı histogram. |
| **Ses editörü** | Kırp, böl, dönüştür, birleştir. Normalizasyon, gürültü temizleme, kompresör, sessizlik silme, EQ, high/low-pass, karaoke, koro, flanger, tremolo, vibrato, pitch, hız, yankı, ters çevirme ve fade. |
| **Altyazı ve metin** | SRT/VTT içe ve dışa aktarma, 12 yazı tipi, kenarlık/gölge/arka plan, 8 giriş–çıkış animasyonu, kelime vurgulama ve ekrandan taşma koruması. |
| **PDF Anlatım** | `pdfium` ile PDF görüntüleme; kalem, vurgulayıcı, çizgi, ok, dikdörtgen, elips, metin, silgi, lazer işaretçi ve spot ışığı. Beyaz tahta, odak modu, ders sayacı, çizimli PDF/PNG dışa aktarma. |
| **Yapay Zekâ** | 40+ hazır sağlayıcı (Pollinations/FLUX, OpenAI, Gemini, Grok, Stability, Runway, Luma, Kling, Replicate, fal.ai, yerel Stable Diffusion…). API veya web sitesi modu, özel sağlayıcı şablonları, JSON içe/dışa aktarma, sonucu doğrudan Timeline'a gönderme. |
| **Video İndir** | `yt-dlp` ile YouTube ve benzeri sitelerden 2160p–240p, MP3 veya M4A indirme; sonucu Timeline'a ekleme. |
| **Arayüz** | Koyu/açık tema, vektörel ikon yazı tipi, Türkçe arayüz, yerleşik kullanım kılavuzu ve yardım sayfası. |

### Teknoloji özeti

- **Dil / arayüz:** Rust 2021, `eframe`/`egui` 0.31 (OpenGL/glow)
- **Yakalama:** `xcap` (DXGI), Win32 `PrintWindow`, `wasapi` loopback
- **Medya:** FFmpeg/ffprobe süreç hattı, H.264, AAC/WAV, `image`
- **PDF:** `pdfium-render`
- **Diğer:** `serde`/`serde_json`, `crossbeam-channel`, `global-hotkey`, `rfd`, `chrono`

## Hızlı başlangıç

1. [Releases](https://github.com/emrullahalkac72-beep/ScreenCraft/releases) sayfasından en güncel `ScreenCraft-v1.0.34-win64.zip` dosyasını indirin.
2. ZIP'i bir klasöre çıkarın. `ScreenCraft.exe` ve `pdfium.dll` aynı klasörde kalmalıdır.
3. FFmpeg'in kurulu ve `PATH` içinde olduğunu doğrulayın:

   ```powershell
   ffmpeg -version
   ffprobe -version
   ```

4. `ScreenCraft.exe` dosyasını çalıştırın. İlk açılışta **Kayıt › Çıktı Klasörü** ayarını kontrol edin ve kısa bir deneme kaydı alın.

> **Not:** Video İndir modülü ilk kullanımda `yt-dlp.exe` dosyasını `%USERPROFILE%\.screencraft\bin` klasörüne indirir. YouTube indirmeleri için ayrıca [Deno](https://deno.com/) önerilir (`winget install DenoLand.Deno`).

## Gereksinimler

| Bileşen | Zorunlu mu? | Açıklama |
|---|---|---|
| Windows 10/11 x64 | Evet | Uygulama Windows'a özgü yakalama ve ses API'lerini kullanır. |
| FFmpeg + ffprobe | Evet | Kayıt kodlama, kırpma, birleştirme, dönüştürme, timeline dışa aktarma ve proxy üretimi. `PATH` içinde olmalı. |
| `pdfium.dll` | PDF için | Release ZIP'inde gelir. Kaynaktan derlemede `build.rs` otomatik indirir. |
| `yt-dlp` | Video İndir için | Uygulama içinden kurulabilir/güncellenebilir. |
| Deno | YouTube için önerilir | `yt-dlp` JavaScript çalıştırıcısı. |
| Rust stable + MSVC | Kaynaktan derleme | `rustup`, Visual Studio C++ Build Tools ve Windows SDK. |

## Kaynaktan derleme

```powershell
git clone https://github.com/emrullahalkac72-beep/ScreenCraft.git
cd ScreenCraft

# Rust stable kurulu değilse: https://rustup.rs
cargo build --release

# PDFium DLL'i otomatik indirilemezse:
.\tools\prepare-pdfium.ps1
# veya kendi DLL'inizi gösterin:
$env:PDFIUM_DLL_PATH = "C:\yol\pdfium.dll"
cargo build --release

.\target\release\ScreenCraft.exe
```

`build.rs` Windows x64 hedefinde şunları yapar:

- `ScreenCraft.ico` ve sürüm bilgilerini EXE kaynaklarına gömer (harici araç gerekmez; GNU araç zincirinde `windres` kullanılır).
- `pdfium.dll` dosyasını `PDFIUM_DLL_PATH`, mevcut hedef klasörü veya resmî `pdfium-binaries` sürümünden temin edip EXE'nin yanına kopyalar.

Hata ayıklama derlemesi: `cargo run`. Sürüm derlemesi LTO, `codegen-units = 1` ve simge sıyırma ile optimize edilir.

## Klavye kısayolları

### Global

| Tuş | Eylem |
|---|---|
| `F9` | Kayıt başlat |
| `F10` | Duraklat / devam et |
| `F11` | Durdur |
| `F12` | Ekran görüntüsü |
| Atanabilir | Çizim modu aç/kapat |

### Timeline

| Tuş | Eylem |
|---|---|
| `Ctrl+S` | Projeyi kaydet |
| `Ctrl+Shift+S` | Farklı kaydet |
| `Ctrl+O` | Proje aç |
| `Ctrl+Z` | Geri al |
| `Ctrl+Y` / `Ctrl+Shift+Z` | Yinele |
| `Delete` | Seçili öğeyi sil |

### PDF Anlatım

| Tuş | Eylem |
|---|---|
| `←` `→` `PgUp` `PgDn` `Boşluk` | Sayfa değiştir |
| `Home` / `End` | İlk / son sayfa |
| `Ctrl` + tekerlek, `+` / `-` | Yakınlaştır / uzaklaştır |
| `Ctrl+0` | Genişliğe sığdır |
| `V P H I A R O T E L S` | Kaydır, kalem, vurgulayıcı, çizgi, ok, dikdörtgen, elips, metin, silgi, lazer, spot |
| `Ctrl+Z` / `Ctrl+Y` | Geri al / yinele |
| `Del` | Sayfadaki çizimleri temizle |
| `Esc` | Odak modundan çık |

Kısayollar **Ayarlar › Kısayol Tuşları** bölümünden değiştirilebilir. Ayrıntılı kullanım için [KULLANIM_KILAVUZU.md](KULLANIM_KILAVUZU.md).

## Proje yapısı

```text
ScreenCraft/
├─ src/
│  ├─ main.rs              # Giriş noktası, pencere ve DPI ayarları
│  ├─ app.rs               # Ana arayüz, modül yönlendirme, durum
│  ├─ app/
│  │  ├─ record.rs         # Kayıt, ayarlar ve yardım sekmeleri
│  │  ├─ edit.rs           # Video/ses düzenleme ve görselden video
│  │  ├─ timeline_ui.rs    # Timeline arayüzü
│  │  ├─ timeline_ui/
│  │  │  └─ dialogs.rs     # Geçiş, metin, efekt ve dışa aktarma pencereleri
│  │  ├─ color_panel.rs    # Renk düzenleme ve histogram
│  │  ├─ pdf_view.rs       # PDF anlatım modülü
│  │  ├─ ai_view.rs        # Yapay zekâ modülü
│  │  ├─ download_ui.rs    # Video indirme sayfası
│  │  ├─ overlay.rs        # Şeffaf çizim katmanı ve bölge seçici
│  │  └─ window_pick.rs    # Pencere / web sayfası seçici
│  ├─ recorder.rs          # Ekran, webcam ve ses kayıt motoru
│  ├─ window_capture.rs    # Arka plan pencere yakalama
│  ├─ stream.rs            # RTMP canlı yayın
│  ├─ timeline.rs          # Timeline modeli, efektler ve FFmpeg dışa aktarma
│  ├─ media.rs             # Video/ses editörü ve görselden video
│  ├─ ai.rs                # Sağlayıcı şablonları ve üretim iş akışı
│  ├─ draw.rs              # Çizim modeli ve rasterleştirme
│  ├─ textfx.rs            # Metin/altyazı yerleşimi ve SRT
│  ├─ pdf.rs               # PDFium arka ucu
│  ├─ proxy.rs             # Proxy video üretimi
│  ├─ downloader.rs        # yt-dlp entegrasyonu
│  ├─ motion.rs            # Animasyon ve dönüşümler
│  ├─ model.rs             # Ayarlar ve proje veri tipleri
│  ├─ theme.rs, icons.rs   # Tema ve ikon yazı tipi
│  └─ util.rs              # FFmpeg, dosya yolları ve yardımcılar
├─ assets/                 # İkon yazı tipi, uygulama simgesi, çizim varlıkları
├─ tools/                  # İkon üretimi, PDFium hazırlığı
├─ docs/                   # Ekran görüntüsü, mimari ve Word kılavuzu
├─ build.rs                # Windows kaynakları + PDFium indirme
├─ Cargo.toml / Cargo.lock
├─ KULLANIM_KILAVUZU.md    # Uygulamaya gömülen ayrıntılı kılavuz
└─ ScreenCraft.ico
```

## Mimari

Ayrıntılı açıklama: **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)**

Özet akış:

```text
Ekran (xcap/DXGI) ─┐
Pencere (PrintWindow) ─┤
Webcam (ffmpeg dshow) ─┼─► kare işleme ─► çizim/PiP/zoom/filigran ─► ffmpeg (H.264) ─► MP4
Mikrofon (ffmpeg) ─────┤                                             └─► ffmpeg (RTMP)
Sistem sesi (WASAPI) ──┘─► WAV karıştırma ─► mux
```

- **UI:** Tek iş parçacıklı egui döngüsü; uzun işler (kayıt, FFmpeg, AI, PDF render, indirme) arka plan iş parçacıkları ve `mpsc`/`crossbeam` kanallarıyla yürütülür.
- **Kayıt:** Ekran kareleri `xcap` ile alınır, işlenir ve FFmpeg'in `stdin` hattına BGR/RGBA olarak yazılır. Ses ayrı WAV olarak toplanır, kayıt sonunda video ile birleştirilir.
- **Timeline:** Proje `.aptproj` JSON'udur; medya yollarını saklar, dosyaları gömmaz. Dışa aktarma FFmpeg `filter_complex` grafiğiyle (xfade, drawtext, overlay, LUT, hız) yapılır; proxy yalnızca önizlemede kullanılır.
- **PDF:** `pdfium-render` ayrı iş parçacığında sayfa rasterleştirir; notlar vektörel modelde tutulur ve görüntü tabanlı PDF/PNG olarak dışa aktarılır.
- **AI:** Sağlayıcılar JSON şablonlarıdır; HTTP çağrıları Windows'un `curl.exe` aracıyla yapılır, sonuç indirilir veya web modunda İndirilenler klasörü izlenir.

## Testler ve CI

```powershell
cargo test
```

Testler metin yerleşimi, ses karıştırma, kayıt zamanlaması, timeline modeli ve pencere başlığı ayrıştırma gibi saf mantık birimlerini kapsar. GitHub Actions, Windows üzerinde `cargo build` ve `cargo test` çalıştırır. Etiket (`v*`) push edildiğinde Release iş akışı EXE + `pdfium.dll` paketini üretir.

## Veriler, gizlilik ve güvenlik

| Yol | İçerik |
|---|---|
| `%USERPROFILE%\.ekran_kayit_pro.json` | Kullanıcı ayarları (çıktı klasörü, FPS, kalite, kısayollar, tema, AI sağlayıcıları) |
| `%USERPROFILE%\Videos` | Varsayılan kayıt çıktıları |
| `%USERPROFILE%\.aptoza_timeline_autosave.aptproj` | 30 saniyede bir yazılan otomatik kurtarma dosyası |
| `%USERPROFILE%\.aptoza_proxy` | Proxy video önbelleği |
| `%USERPROFILE%\.screencraft\bin` | Uygulama içinden kurulan `yt-dlp.exe` |
| `<çıktı>\AI` | Yapay zekâ ile üretilen dosyalar |

- Proje dosyaları medyayı **içine kopyalamaz**; yalnızca yolları saklar. Projeyi medyasıyla birlikte yedekleyin.
- API anahtarları ve yayın anahtarları varsayılan olarak diske yazılmaz. "Hatırla" seçeneği açılırsa ayar dosyasında **düz metin** olarak saklanır; ortak kullanılan bilgisayarlarda açmayın.
- Ücretli AI servisleri her istekte hesabınızdan ücret düşebilir. Üretilen içeriklerin lisans koşulları servise göre değişir.
- Yalnızca indirme hakkınız olan içerikleri indirin ve platformların kullanım koşullarına uyun.

Güvenlik açığı bildirimi için [SECURITY.md](SECURITY.md) dosyasına bakın.

## Katkı sağlama

Katkılar memnuniyetle karşılanır. Başlamadan önce [CONTRIBUTING.md](CONTRIBUTING.md) dosyasını okuyun; hata bildirimi ve özellik talebi için hazır şablonları kullanın. Büyük değişikliklerde önce bir issue açıp yaklaşımı tartışın.

## Lisans

Bu proje **MIT Lisansı** ile lisanslanmıştır. Ayrıntılar için [LICENSE](LICENSE).

Telif hakkı © 2026 **Emrullah ALKAÇ**.

## Geliştirici

- **Emrullah ALKAÇ** — geliştirici / yayıncı
- GitHub: [@emrullahalkac72-beep](https://github.com/emrullahalkac72-beep)
- YouTube: [@yazılımhocası-p9c](https://www.youtube.com/@yaz%C4%B1l%C4%B1mhocas%C4%B1-p9c)
- Ayrıntılı kullanım: [KULLANIM_KILAVUZU.md](KULLANIM_KILAVUZU.md)

---

<details>
<summary><strong>English summary</strong></summary>

ScreenCraft is a Windows desktop media suite built with Rust and egui. It combines screen/window/webcam recording, WASAPI system audio, live annotation, RTMP streaming, a multi-layer video timeline with 38 transitions and 3D LUT color grading, an audio editor, PDF presentation tools, yt-dlp downloads, and AI image/video generation into one application. FFmpeg is used as the external media engine. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the module map and build details above.

</details>
