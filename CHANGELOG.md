# Değişiklik Günlüğü

Bu proje [Semantic Versioning](https://semver.org/lang/tr/) ve [Keep a Changelog](https://keepachangelog.com/tr/1.1.0/) biçimini izler.

## [Yayınlanmadı]

### Eklenecek

- Windows dışı platformlar için deneysel yakalama ve ses arka uçları.
- Timeline için ek hazır şablonlar ve örnek proje.

## [1.0.34] - 2026-12-06

### Eklendi

- **Kayıt:** Tam ekran, bölge ve pencere/web sayfası kaydı; pencere arkada kalsa bile yakalama ve siyah karede otomatik ekran kırpma yedeği.
- **Kayıt:** 10–60 FPS, CRF 16–28 H.264, sabit kare hızı, 2 saniyelik anahtar kare aralığı ve faststart MP4.
- **Ses:** Mikrofon ve WASAPI sistem sesi; kayıt süresine hizalı karıştırma, sessizlik doldurma ve taşan paketleri kırpma.
- **Görsel:** Yuvarlak/daire webcam PiP, şeffaf çizim katmanı, imleç vurgusu, canlı zoom, otomatik imleç takipli zoom ve filigran.
- **Yayın:** YouTube, Twitch, Facebook ve özel RTMP/RTMPS sunucularına eşzamanlı canlı yayın; atlanan kare sayacı.
- **Timeline:** 4 video, 4 metin ve 4 şekil/görsel katmanı; 38 geçiş; mıknatıs; ripple silme; 100 adım geri al/yinele; otomatik kurtarma.
- **Renk:** Işık/renk/RGB/renk dengesi/eğri panelleri, 3B LUT, hazır görünümler ve canlı histogram.
- **Ses editörü:** Kırpma, bölme, dönüştürme, birleştirme; normalizasyon, denoise, kompresör, EQ, karaoke, modülasyon ve yaratıcı efektler.
- **Metin/altyazı:** SRT/VTT içe–dışa aktarma, animasyonlu metin, kelime vurgulama ve taşma koruması.
- **PDF Anlatım:** PDFium görüntüleme, 11 anlatım aracı, beyaz tahta, odak modu, ders sayacı ve çizimli PDF/PNG çıktısı.
- **Yapay Zekâ:** 40+ hazır sağlayıcı, API ve web modu, özel şablonlar, JSON içe/dışa aktarma, sonucu Timeline'a aktarma.
- **Video İndir:** `yt-dlp` kurulumu/güncellemesi ve kalite seçimli indirme.
- **Altyapı:** Proxy video önizlemesi, medya kütüphanesi, global kısayollar, zamanlanmış kayıt, koyu/açık tema ve yerleşik kullanım kılavuzu.
- **Proje:** MIT lisansı, README, ayrıntılı kullanım kılavuzu, mimari belgesi, GitHub Actions CI/Release iş akışları ve issue/PR şablonları.

### Düzeltildi

- Windows'ta `wgpu` swapchain'in opak olması nedeniyle şeffaf çizim katmanının siyah görünmesi; OpenGL (glow) arka ucuna geçildi.
- Pencere kaydında doğrudan yakalamanın siyah kare ürettiği uygulamalarda otomatik ekran kırpma yedeği.
- Timeline dışa aktarımında ses, metin ve şekil zamanlarının kaymasına yol açan boşlukların siyah/sessiz parça olarak korunması.

### Güvenlik

- API ve yayın anahtarları varsayılan olarak diske yazılmaz; yalnızca kullanıcı isterse ayar dosyasında saklanır.

[Yayınlanmadı]: https://github.com/emrullahalkac72-beep/ScreenCraft/compare/v1.0.34...HEAD
[1.0.34]: https://github.com/emrullahalkac72-beep/ScreenCraft/releases/tag/v1.0.34
