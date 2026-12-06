# Mimari

Bu belge, ScreenCraft'ın modüllerini, veri akışlarını ve genişletme noktalarını özetler. Kullanıcı odaklı ayrıntılar için [KULLANIM_KILAVUZU.md](../KULLANIM_KILAVUZU.md) dosyasına bakın.

## Genel bakış

ScreenCraft, tek pencereli bir `eframe`/`egui` uygulamasıdır. Arayüz ana iş parçacığında çizilir; kayıt, kodlama, FFmpeg dönüşümleri, PDF rasterleştirme, AI istekleri ve indirmeler arka plan iş parçacıklarında veya harici süreçlerde yürür. UI ile arka plan arasındaki iletişim `mpsc`/`crossbeam-channel`, `Arc<Mutex<_>>` ve atomik bayraklarla sağlanır.

```mermaid
flowchart LR
    subgraph Yakalama
        A[Ekran / xcap] --> F[Kare işleme]
        B[Pencere / PrintWindow] --> F
        C[Webcam / ffmpeg dshow] --> F
        F --> D[Çizim, PiP, zoom, imleç, filigran]
    end
    D --> E[ffmpeg: libx264]
    E --> G[(MP4)]
    D --> H[ffmpeg: RTMP]
    H --> I((YouTube / Twitch / özel))

    subgraph Ses
        J[Mikrofon / ffmpeg] --> K[WAV + hizalama]
        L[WASAPI loopback] --> K
        K --> E
    end

    subgraph Kurgu
        M[.aptproj] --> N[Timeline modeli]
        N --> O[Önizleme / proxy]
        N --> P[ffmpeg filter_complex]
        P --> G
    end
```

## Modül haritası

| Dosya | Sorumluluk |
|---|---|
| `src/main.rs` | `eframe` başlatma, OpenGL (glow) arka ucu, DPI'ya göre pencere boyutu, simge. |
| `src/app.rs` | `App` durumu; `Nav` modülleri (Kayıt, Düzenleme, Timeline, Ses, Video İndir, PDF, AI, Ayarlar, Yardım), kenar çubuğu, üst araç şeridi, global kısayollar, zamanlayıcı, tema. |
| `src/app/record.rs` | Kayıt kaynakları, webcam ve ses ayarları, ayarlar/yardım sekmeleri, canlı webcam önizlemesi. |
| `src/app/edit.rs` | Video kırpma/birleştirme/dönüştürme ve ses editörü formları; görselden video. |
| `src/app/timeline_ui.rs` | Timeline önizlemesi, cetvel, katmanlar, sürükleme/kırpma, seçim, dışa aktarma akışı. |
| `src/app/timeline_ui/dialogs.rs` | Geçiş seçici, metin/şekil editörü, klip efektleri, proxy ve dışa aktarma pencereleri. |
| `src/app/color_panel.rs` | Renk paneli, histogram, LUT ve hazır görünümler. |
| `src/app/pdf_view.rs` | PDF sayfası, araçlar, beyaz tahta, lazer/spot, ders sayacı, kaydetme. |
| `src/app/ai_view.rs` | Prompt/stil/boyut formu, sağlayıcı listesi, sonuçlar, web indirme izleyicisi. |
| `src/app/download_ui.rs` | `yt-dlp` ile bağlantı bilgisi, kalite seçimi, indirme ve Timeline'a ekleme. |
| `src/app/overlay.rs` | Windows'ta `UpdateLayeredWindow` tabanlı şeffaf çizim katmanı ve bölge seçici. |
| `src/app/window_pick.rs` | Açık pencerelerin küçük resimli listesi, tarayıcı filtresi, üstten kırpma. |
| `src/recorder.rs` | Kayıt motoru: monitör/bölge/pencere seçimi, kare döngüsü, PiP, zoom, imleç, filigran, FFmpeg encoder, ses döngüleri, WAV birleştirme, webcam çözünürlük sorgusu. |
| `src/window_capture.rs` | `PrintWindow` ile pencere yakalama, siyah kare tespiti, ekran kırpma yedeği, pencere listesi. |
| `src/stream.rs` | Ayrı FFmpeg süreciyle RTMP/RTMPS; bağlantı kopsa bile kaydı sürdürme, anahtar gizleme, sayaçlar. |
| `src/timeline.rs` | `Project`, `Clip`, `ClipEffects`, `TextOverlay`, `AudioTrack`, `Asset`, `Transition`, `UndoStack`; `.aptproj` kaydet/aç; FFmpeg filtre grafiği ve dışa aktarma. |
| `src/media.rs` | `VideoEditor`, `AudioEditor`, `AudioEffectsEngine`, `ImageItem`; FFmpeg komut üretimi ve önizleme. |
| `src/ai.rs` | `Provider` şablonları, `AiSettings`, `curl.exe` ile istek, yoklama, base64/URL sonuç çıkarma, indirme izleme. |
| `src/pdf.rs` | `pdfium-render` bağlama, ayrı iş parçacığında sayfa render kuyruğu, not modeli, çizimli PDF/PNG dışa aktarma. |
| `src/proxy.rs` | Düşük çözünürlüklü, sık anahtar kareli proxy üretimi ve önbellek yönetimi. |
| `src/downloader.rs` | `yt-dlp` bulma/kurma/güncelleme, bilgi sorgusu, indirme ve iptal. |
| `src/draw.rs` | Çizim araçları, op modeli, kareye rasterleştirme, `ab_glyph` ile metin. |
| `src/textfx.rs` | Metin/altyazı satır kırma, sığdırma, konumlandırma; SRT/VTT oku/yaz. |
| `src/motion.rs` | Giriş/çıkış animasyonları ve dönüşümler; önizleme ve FFmpeg ifadeleri aynı formülleri kullanır. |
| `src/model.rs` | `Settings`, `RecorderConfig`, `StreamConfig`, `Shortcuts`, `Region`, `WindowTarget`; JSON ayarları. |
| `src/util.rs` | FFmpeg/ffprobe, konsol gizleme, yollar, zaman damgası, ekran görüntüsü, aygıt listeleri. |
| `src/theme.rs`, `src/icons.rs` | Koyu/açık tema; `assets/aptoza_icons.ttf` ikon yazı tipi. |
| `build.rs` | Windows VERSIONINFO/ikon kaynağı; x64 Windows'ta `pdfium.dll` temini. |

## Kayıt hattı

1. **Hazırlık.** `run_session`, çıktı klasörünü oluşturur; monitör, bölge veya pencereyi çözer. Pencere modunda hedef pencerenin boyutu alınır, tarayıcı üst şeridi `window_crop_top` kadar kırpılır ve genişlik 3840 px ile sınırlanır. Genişlik/yükseklik çift sayıya yuvarlanır (yuv420p uyumu).
2. **Encoder.** FFmpeg `rawvideo/bgr24` girişini `libx264`, `veryfast`, seçilen CRF, `high` profil, `yuv420p`, 2 saniyelik GOP ve `faststart` ile MP4'e yazar. Kareler `pipe:0` üzerinden gönderilir.
3. **Yakalama.** `screen_loop`, hedef FPS'e göre kare üretir. Pencere modunda `window_capture` doğrudan `PrintWindow` dener; siyah kare gelirse ekrandan kırpma yedeğine geçer. Ekran modunda `xcap` kullanılır.
4. **Görsel işleme.** Kareye sırasıyla çizim katmanı, imleç vurgusu, otomatik/canlı zoom, webcam PiP (dikdörtgen/yuvarlak/daire), filigran ve bölge kırpma uygulanır.
5. **Ses.** Mikrofon ve/veya sistem sesi ayrı ham akışlara yazılır. Kayıt sonunda `finalize_audio` / `combine_raw_audio`, duraklatmalar hariç geçen süreye göre hizalama yapar, eksik örnekleri doldurur, taşanları kırpar ve WAV üretir. FFmpeg son mux'ta videoyu sesle birleştirir.
6. **Yayın.** İstenirse `Streamer`, işlenmiş kareleri ayrı bir FFmpeg sürecine (dshow mikrofon veya sessiz ses) gönderir. Yayın hatası kayıt hattını durdurmaz.

Durum ve hata olayları `EngineEvent` üzerinden UI'ya iletilir. Ana pencere kayıt sırasında ekran dışına alınır; küçük **Araç Paneli** çizim ve kontrol işlevlerini üstlenir.

## Timeline ve dışa aktarma

- Proje modeli `Project` içinde serileştirilir: klipler, kırpma aralıkları, hız, efektler, renk ayarları, geçişler, metinler, şekiller/görseller, ses parçaları, medya kütüphanesi, dışa aktarma çözünürlüğü ve zoom.
- `.aptproj` bir JSON dosyasıdır ve **medyayı gömmez**; yolları saklar. Eksik dosyalar açılışta bildirilir.
- Katmanlar: ana video (V1), üst videolar (V2–V4), ses, metin (T1–T4) ve şekil/görsel (S1–S4). Aynı katmanda çakışma engellenir; üst satırlar önizlemede ve çıktıda daha üstte çizilir.
- Geri al/yinele `UndoStack` ile son 100 durumu tutar. Otomatik kurtarma 30 saniyede bir `~/.aptoza_timeline_autosave.aptproj` dosyasına yazılır.
- Dışa aktarma `TimelineState::export` içinde FFmpeg `filter_complex` grafiği kurar: kırpma, hız (`atempo` zinciri), renk/filtre zinciri (`build_clip_vf`), `xfade` geçişleri, `drawtext`, `overlay`, 3B LUT ve ses karışımı. Boşluklar siyah/sessiz parça olarak korunur.
- Proxy yalnızca önizleme içindir; dışa aktarma her zaman orijinal medyayla yapılır.

## PDF

`pdf.rs`, PDFium'u önce EXE klasöründe, sonra çalışma klasöründe, en son sistem kütüphanesinde arar. Sayfa rasterleştirme ayrı bir iş parçacığında kuyruklanır; UI yalnızca hazır dokuları çizer. Notlar (kalem, vurgulayıcı, şekil, metin) sayfa indeksine bağlı vektörel nesnelerdir. Dışa aktarma, sayfaları notlarla birlikte görüntü tabanlı PDF veya PNG olarak yazar.

## Yapay zekâ

Her sağlayıcı bir `Provider` şablonudur:

- `kind` (görsel/video), `mode` (API/web), `pricing`
- HTTP yöntemi, adres, başlıklar, gövde türü ve gövde şablonu
- sonuç yolu (`data.0.url` gibi), iş kimliği/yoklama alanları, zaman aşımı

`{prompt}`, `{negative}`, `{model}`, `{key}`, `{width}`, `{height}`, `{size}`, `{aspect}`, `{duration}`, `{seed}`, `{id}`, `{poll}` ve `{$yol}` değişkenleri istek öncesi doldurulur. HTTP çağrıları `curl.exe` ile yapılır; yanıt JSON'undan base64 veri, `data:` URL'si veya medya adresi otomatik çıkarılır. Uzun süren video işleri yoklanır. Web modunda tarayıcı açılır, prompt panoya kopyalanır ve İndirilenler klasöründeki yeni dosyalar izlenir.

## Harici süreçler ve dosya sistemi

| Araç / dosya | Kullanım |
|---|---|
| `ffmpeg` / `ffprobe` | Kayıt, mux, dönüştürme, efekt, proxy, yayın, dışa aktarma, süre/örnekleme sorgusu. |
| `yt-dlp.exe` | Video indirme; `%USERPROFILE%\.screencraft\bin` içine kurulur. |
| `curl.exe` | AI HTTP istekleri (Windows 10 1803+ ile gelir). |
| `pdfium.dll` | PDF render; EXE yanında veya sistemde. |
| `~/.ekran_kayit_pro.json` | Ayarlar. Anahtarlar yalnızca "hatırla" açıksa yazılır. |
| `~/.aptoza_timeline_autosave.aptproj` | Otomatik kurtarma. |
| `~/.aptoza_proxy` | Proxy önbelleği. |

Windows'ta tüm alt süreçler `util::cmd` ile `CREATE_NO_WINDOW` kullanılarak başlatılır; böylece konsol penceresi açılmaz. FFmpeg çıktısı hata ayıklama için günlük dosyalarına yönlendirilebilir.

## Genişletme noktaları

- **Yeni AI sağlayıcı:** Uygulama içinden şablon ekleyin veya `src/ai.rs` içindeki `builtin_providers()` listesine ekleyin.
- **Yeni geçiş:** `src/timeline.rs` içindeki `TRANSITIONS` tablosuna FFmpeg `xfade` adını ekleyin; UI otomatik listeler.
- **Yeni ses efekti:** `AudioEffectsParams` alanı ve `AudioEffectsEngine` filtre zinciri; form `src/app/edit.rs` içinde.
- **Yeni çizim aracı:** `draw::Tool`, rasterleştirme ve `src/app/overlay.rs` araç çubuğu.
- **Yeni tema rengi:** `src/theme.rs` içindeki merkezi renk fonksiyonları.

## Bilinen sınırlar

- Uygulama Windows 10/11 x64 için tasarlanmıştır; WASAPI, `PrintWindow`, `UpdateLayeredWindow` ve Windows ses aygıtı sorguları Windows'a özgüdür.
- FFmpeg kurulu değilse kayıt/düzenleme/timeline dışa aktarma çalışmaz; uygulama kullanıcıya uyarı gösterir.
- PDF için `pdfium.dll` ve Visual C++ Redistributable x64 gerekir.
- Timeline projeleri medyayı taşımaz; proje ve medya birlikte yedeklenmelidir.

## Test stratejisi

Birim testleri saf mantığa odaklanır: metin yerleşimi (`textfx`), ses karıştırma ve zamanlama (`recorder`), kare/süre hesapları, timeline modeli ve geçişler, pencere başlığı ayrıştırma. Donanım ve FFmpeg gerektiren akışlar manuel kontrol listeleriyle doğrulanır ([KULLANIM_KILAVUZU.md](../KULLANIM_KILAVUZU.md) › Kontrol Listeleri).
