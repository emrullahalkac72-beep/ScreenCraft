# Katkı Sağlama Rehberi

ScreenCraft'a ilgi gösterdiğiniz için teşekkürler. Bu rehber, katkıların projeyle uyumlu ve incelenebilir olmasını sağlar.

## Başlamadan önce

- Küçük düzeltmeler (yazım hatası, belge, bariz hata) için doğrudan pull request açabilirsiniz.
- Yeni özellikler, büyük refaktörler veya davranış değişiklikleri için önce bir **issue** açıp yaklaşımı tartışın.
- Güvenlik açıklarını herkese açık issue olarak **bildirmeyin**; [SECURITY.md](SECURITY.md) izleyin.
- Bir hata bildirirken sürüm, Windows sürümü, FFmpeg sürümü, yeniden üretme adımları ve hata metnini ekleyin.

## Geliştirme ortamı

Gereksinimler:

- Windows 10/11 x64
- [Rust stable](https://rustup.rs) (`rustup default stable`)
- Visual Studio C++ Build Tools + Windows SDK
- FFmpeg ve ffprobe (`PATH` içinde)
- İsteğe bağlı: `pdfium.dll` (yoksa `build.rs` indirir)

```powershell
git clone https://github.com/emrullahalkac72-beep/ScreenCraft.git
cd ScreenCraft
cargo build
cargo test
cargo run
```

Sürüm derlemesi:

```powershell
cargo build --release
.\target\release\ScreenCraft.exe
```

## Kod stili

- `cargo fmt` ve `cargo clippy` kullanın; yeni uyarı bırakmayın.
- Mevcut modül ve isimlendirme düzenine uyun (`app/` alt modülleri, `model.rs` veri tipleri, `util.rs` yardımcıları).
- Kullanıcıya görünen metinler Türkçe, kod yorumları Türkçe veya İngilizce olabilir; tutarlı olun.
- UI çizimini ana iş parçacığında, ağır işleri arka plan iş parçacıklarında yapın; kanal (`mpsc`/`crossbeam`) ve `Arc<Mutex<_>>` desenlerini izleyin.
- Harici süreçleri `util::cmd` / `util::ffmpeg` üzerinden ve Windows'ta konsol penceresi açmadan başlatın.
- Yeni bir harici araç ekliyorsanız yol bulma, hata mesajı ve kullanıcıya durum bildirimi ekleyin.

## Testler

```powershell
cargo test
```

- Saf mantık (yerleşim, zamanlama, model, ayrıştırma) için birim testi ekleyin.
- FFmpeg, ekran, kamera veya mikrofon gerektiren testleri varsayılan test paketine bağlamayın; gerekirse `#[ignore]` kullanın.
- Bir hata düzeltiyorsanız mümkünse hatayı yakalayan bir test ekleyin.

## Commit ve pull request

- Commit mesajları kısa, emir kipinde ve kapsam belirtir olsun: `recorder: WASAPI tamponunu düzelt`, `timeline: geçiş süresini sınırla`.
- Her PR tek bir konuya odaklanmalı; ilgisiz biçimlendirme değişikliklerini ayrı tutun.
- PR açıklamasında **ne**, **neden** ve **nasıl test edildi** bölümlerini doldurun.
- UI değişikliklerinde önce/sonra ekran görüntüsü ekleyin.
- `cargo fmt --check`, `cargo clippy` ve `cargo test` temiz olmalıdır.

## Lisans

Katkı göndererek, katkınızın projenin [MIT Lisansı](LICENSE) altında yayınlanmasına izin vermiş olursunuz. Üçüncü taraf kod veya varlık ekliyorsanız lisans uyumluluğunu belirtin.
