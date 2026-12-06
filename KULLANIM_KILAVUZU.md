# ScreenCraft — Ayrıntılı Kullanım Kılavuzu

**Ekran Kaydedici · Video / Ses Editörü · PDF Anlatım · Yapay Zeka**

**Sürüm 1.0.34**
**Geliştirici / Yayıncı:** Emrullah ALKAÇ

---

## İçindekiler

1. [Uygulamayı Tanıma](#1-uygulamayı-tanıma)
2. [Kurulum, İlk Çalıştırma ve Dosyalar](#2-kurulum-ilk-çalıştırma-ve-dosyalar)
3. [Arayüzün Kullanımı](#3-arayüzün-kullanımı)
4. [Ekran Kaydı: Kaynak ve Alan Seçimi](#4-ekran-kaydı-kaynak-ve-alan-seçimi)
5. [FPS, Kalite ve Kayıt Profili](#5-fps-kalite-ve-kayıt-profili)
6. [Ses Kaynağı ve Senkronizasyon](#6-ses-kaynağı-ve-senkronizasyon)
7. [Webcam ve PiP Katmanı](#7-webcam-ve-pip-katmanı)
8. [Çizim, İmleç Vurgusu ve Zoom](#8-çizim-imleç-vurgusu-ve-zoom)
9. [Filigran ve Görsel Kimlik](#9-filigran-ve-görsel-kimlik)
10. [Zamanlı Kayıt ve Kısayollar](#10-zamanlı-kayıt-ve-kısayollar)
11. [Canlı Yayın (RTMP)](#11-canlı-yayın-rtmp)
12. [Video Düzenleme](#12-video-düzenleme)
13. [Görselden Video Üretme](#13-görselden-video-üretme)
14. [Ses Editörü](#14-ses-editörü)
15. [Timeline: Kurgu Alanını Tanıma](#15-timeline-kurgu-alanını-tanıma)
16. [Klip, Katman ve Ses Düzenleme](#16-klip-katman-ve-ses-düzenleme)
17. [Renk Düzenleme Paneli](#17-renk-düzenleme-paneli)
18. [Proxy Video](#18-proxy-video)
19. [Metin, Altyazı ve Animasyonlar](#19-metin-altyazı-ve-animasyonlar)
20. [Geçişler, Mıknatıs, Ripple ve Geçmiş](#20-geçişler-mıknatıs-ripple-ve-geçmiş)
21. [Proje Kaydetme, Açma ve Kurtarma](#21-proje-kaydetme-açma-ve-kurtarma)
22. [Dışa Aktarma ve Kalite Kontrol](#22-dışa-aktarma-ve-kalite-kontrol)
23. [PDF Anlatım](#23-pdf-anlatım)
24. [Yapay Zeka ile Görsel ve Video Üretimi](#24-yapay-zeka-ile-görsel-ve-video-üretimi)
25. [Ayarlar ve Yapılandırma](#25-ayarlar-ve-yapılandırma)
26. [Klavye Kısayolları Özeti](#26-klavye-kısayolları-özeti)
27. [Önerilen İş Akışları](#27-önerilen-iş-akışları)
28. [Sorun Giderme](#28-sorun-giderme)
29. [Kontrol Listeleri](#29-kontrol-listeleri)
30. [Terimler Sözlüğü](#30-terimler-sözlüğü)
31. [Hakkında ve Destek](#31-hakkında-ve-destek)

> **Not:** İçindekiler'deki başlıklar tıklanabilir bağlantıdır. Kutularda kullanılan simgeler: **Not** (bilgi), **İpucu** (öneri), **Dikkat** (olası sorun), **Önemli** (mutlaka uyulması gereken).

---

## 1. Uygulamayı Tanıma

ScreenCraft; ekran kaydı, webcam katmanı, ses yakalama, canlı çizim ve yakınlaştırma, canlı yayın, video/ses düzenleme, çok katmanlı timeline kurgusu ve PDF üzerinden ders anlatımını tek bir çalışma alanında birleştiren bir masaüstü medya uygulamasıdır. Sol kenar çubuğunda yedi ana modül bulunur:

| Modül | Ne için kullanılır? |
|---|---|
| Kayıt | Ekran, bölge, pencere/web sayfası, webcam ve ses kaynaklarını ayarlayıp kayıt almak; canlı yayın başlatmak. |
| Düzenleme | Videoyu kırpmak, birleştirmek, biçim dönüştürmek ve görsellerden video üretmek. |
| Timeline | Birden çok video/ses klibini, metni, altyazıyı, şekli ve görsel katmanını zaman ekseninde kurgulamak. |
| Ses Editörü | Ses dosyalarını kırpmak, bölmek, dönüştürmek, birleştirmek ve efektlemek. |
| PDF Anlatım | PDF veya beyaz tahta üzerinde çizim, lazer işaretçi ve spot ışığı ile ders anlatmak. |
| Yapay Zeka | Prompt ile GPT, Gemini, Grok, FLUX, Runway, Kling vb. araçlardan görsel/video üretip timeline'a aktarmak. |
| Ayarlar | İmleç, filigran, zoom, zamanlayıcı, canlı yayın ve kısayol tercihlerini yönetmek. |
| Yardım | Temel işlevler kılavuzu, kullanım videosu, geliştirici bağlantıları ve sürüm bilgisi. |

> **Önemli:** Kayıt canlı ekran yakalama içindir. Düzenleme tekil dosya işlemleri içindir. Timeline ise çok katmanlı, zaman tabanlı kurgu için kullanılır. İş için doğru modülü seçmek hem süreyi hem de hata olasılığını azaltır.

### Öne çıkan özellikler

- Tam ekran, bölge ve pencere / web sayfası kaydı (pencere arkada kalsa da kayıt sürer).
- 10–60 FPS, CRF 16–28 H.264 kalite, mikrofon + sistem sesi (WASAPI) ile senkron kayıt.
- Yuvarlak köşe veya daire biçiminde webcam PiP katmanı.
- Kayıt sırasında şeffaf çizim katmanı, renk şeridi, imleç vurgusu ve imleç takipli otomatik zoom.
- YouTube, Twitch, Facebook veya özel sunucuya RTMP canlı yayın.
- 4 video katmanlı timeline, 38 geçiş efekti, renk düzenleme paneli, 3B LUT ve proxy video.
- Altyazı (SRT/VTT), animasyonlu metin, kelime vurgulama; proje kaydetme ve otomatik kurtarma.
- PDF Anlatım: kalem, vurgulayıcı, lazer, spot ışığı, beyaz tahta, odak modu ve ders sayacı.

---

## 2. Kurulum, İlk Çalıştırma ve Dosyalar

### Paket ve çalıştırma

Dağıtım paketindeki `ScreenCraft.exe` dosyasını çalıştırarak uygulamayı başlatın. Kaynak koddan derleme yapacak geliştiriciler için proje Rust/Cargo tabanlıdır (egui/eframe arayüz kitaplığı); kök dizindeki `Cargo.toml` bağımlılıkları tanımlar. Normal kullanıcı kurulumu için derleme gerekmez.

### Gereksinimler

| Bileşen | Neden gerekli? | Nasıl doğrulanır? |
|---|---|---|
| FFmpeg | Kayıt kodlama, video/ses kırpma, birleştirme, dönüştürme, timeline dışa aktarma ve proxy üretimi | Komut İstemi'nde `ffmpeg -version` sürüm bilgisi göstermeli |
| pdfium.dll | PDF Anlatım modülünde PDF sayfalarını görüntülemek | `pdfium-win-x64` paketindeki dosya `ScreenCraft.exe` ile aynı klasörde olmalı |
| Windows ses aygıtı | Sistem sesini WASAPI loopback ile yakalamak | Ses ayarlarında varsayılan hoparlör/kulaklık seçili olmalı |

> **Dikkat:** FFmpeg bulunamazsa Kayıt ekranında "ffmpeg bulunamadı!" uyarısı, Düzenleme ekranında "Bu modül ffmpeg gerektirir." mesajı görünür. FFmpeg'in `bin` klasörünü PATH'e ekleyip uygulamayı yeniden başlatın.

### İlk açılışta yapılacaklar

1. Uygulamayı başlatın ve ana pencerenin tamamen açılmasını bekleyin.
2. Kayıt modülüne geçip **Çıktı Klasörünü** kontrol edin (varsayılan: kullanıcı klasörünüzdeki `Videos`).
3. Ekran kaynağını seçin: tam ekran, bölge veya pencere/web sayfası.
4. FPS ve kaliteyi bilgisayarınızın gücüne göre ayarlayın.
5. Ses kullanacaksanız doğru ses kaynağını belirleyin.
6. Webcam kullanacaksanız kamerayı etkinleştirip **Desteklenen Çözünürlükleri Bul** düğmesine basın.
7. **Kaynakları Kontrol Et** ile aygıtları doğrulayın, ardından kısa bir deneme kaydı alın.

### Uygulamanın kullandığı dosyalar

| Dosya / Klasör | İçerik |
|---|---|
| `~/.ekran_kayit_pro.json` | Kullanıcı ayarları (çıktı klasörü, FPS, kalite, imleç, filigran, zoom, kısayollar, canlı yayın tercihleri) |
| `~/Videos` | Varsayılan kayıt çıktı klasörü (Kayıt ekranından değiştirilebilir) |
| `~/.aptoza_timeline_autosave.aptproj` | Timeline otomatik kurtarma dosyası (30 saniyede bir yazılır) |
| `~/.aptoza_proxy` | Timeline proxy video önbelleği |
| `.aptproj` | Kaydettiğiniz Timeline proje dosyaları |

> **İpucu:** Proje dosyası medya dosyalarını içine kopyalamaz, yalnızca yollarını saklar. Önemli projeleri ve kullandıkları medyayı aynı proje klasöründe tutun ve birlikte yedekleyin.

---

## 3. Arayüzün Kullanımı

Ana pencere üç bölümden oluşur: solda modül kenar çubuğu, üstte ikon araç şeridi, ortada seçili modülün içerik alanı. İkonların üzerine gelindiğinde açıklama (ipucu) görünür.

### Üst araç şeridi

| Düğme | İşlev |
|---|---|
| Yeni | Yeni boş timeline projesi başlatır. |
| Aç | `.aptproj` proje dosyasını açar (Ctrl+O). |
| Kaydet | Projeyi kaydeder (Ctrl+S). |
| Farklı Kaydet | Projeyi yeni ad/konumla kaydeder (Ctrl+Shift+S). |
| Geri Al / Yinele | Son timeline işlemini geri alır veya yineler; işlem yokken soluk görünür. |
| Kayıt Başlat / Duraklat / Durdur | Kayıt oturumunu yönetir. |
| Mikrofon | Mikrofonu kayıt dosyası için açar/susturur. |
| Çizim Modu | Ekran üzerine çizim katmanını açar/kapatır. |
| Video / Ses / Metin / Alt yazı / Şekil / Geçiş ekle | Timeline modülündeyken ilgili öğeyi ekler. |
| Böl | Seçili öğeyi oynatma kafasından ikiye böler. |
| Sesi Ayır / Sesi Kapat | Klip sesini ayrı ses parçasına alır veya dışa aktarmada kapatır. |
| Üst Katman | Videoyu oynatma kafasından itibaren ilk boş üst katmana (V2–V4) ekler. |
| Proxy | Proxy video penceresini açar; üretim ilerlemesini gösterir. |
| Sil | Seçili öğeyi siler (Delete). |
| Yakınlaştır / Uzaklaştır | Timeline zaman ölçeğini değiştirir. |
| Dışa Aktar | Kurguyu video dosyasına dönüştürür. |
| Tema | Koyu ve açık tema arasında geçiş yapar. |

### Kayıt sırasında küçülen pencere ve araç paneli

Kayıt başladığında ana pencere ekran dışına alınır; ekranda yalnızca **Araç Paneli** kalır. Panelde çizim araçları, renk şeridi, kalınlık, zoom, süre sayacı, duraklat, durdur ve mikrofon düğmeleri bulunur. Bir çizim aracı seçmek çizim modunu otomatik açar. Kayıt bittiğinde ana pencere eski konumuna ve boyutuna döner.

> **İpucu:** Paneldeki **Ana sayfaya git** düğmesi kayıt sürerken ana pencereyi geri getirir. Kayıt kesilmez ve pencere kayıt bitene kadar yeniden küçülmez.

### Genel kullanım kuralları

- Dosya seçme penceresinde kaynağı, kaydetme penceresinde hedef ad ve klasörü belirleyin.
- İşlem sürerken durum mesajlarını izleyin (Hazırlanıyor… / İşleniyor… / Tamamlandı).
- Uzun dönüştürme ve dışa aktarma işlemlerinde uygulamayı kapatmayın.
- Hata mesajlarının tam metnini not edin; dosya yolu, codec veya aygıt adı teşhis için önemlidir.

---

## 4. Ekran Kaydı: Kaynak ve Alan Seçimi

Kayıt modülünde **Ekran Kaydı**, **Webcam**, **Ses**, **Video Kalitesi** ve **Canlı Zoom** ayarları ayrı kartlarda düzenlenir.

| Öğe | Ne işe yarar? |
|---|---|
| Ekran Kaydı › Etkin | Ekran yakalamayı açar. Kapatılırsa yalnızca webcam/ses gibi diğer etkin kaynaklar kaydedilir. |
| Tam ekrana dön | Seçili bölge veya pencereyi temizler; kayıt tüm ekranı kapsar. |
| Bölge Seç | Ekranda sürükleyerek yalnızca belirli bir alanı kaydeder. |
| Pencere / Web Sayfası Seç | Belirli bir uygulama penceresini veya tarayıcı penceresini hedefler. |
| Üstten kırp | Tarayıcı sekme şeridi ve adres çubuğunu kayıttan çıkarır. |
| Kaynakları Kontrol Et | Ekran, kamera ve ses kaynaklarının kullanılabilirliğini denetler. |
| Çıktı Klasörü / Çıktı Klasörünü Aç | Kayıtların kaydedileceği yeri seçer veya klasörü açar. |

### Belirli bir bölgeyi kaydetme

1. **Bölge Seç** düğmesine tıklayın.
2. Ekranda çıkan seçim aracıyla kaydedilecek alanı sürükleyerek belirleyin.
3. Seçimin doğru bölümü kapsadığını kontrol edin.
4. Kısa bir test kaydıyla yalnızca seçilen alanın kaydedildiğini doğrulayın.

> **İpucu:** Küçük alan seçmek dosya boyutunu ve işlemci yükünü azaltır; ancak metinlerin okunabilir kalması için alanı gereğinden fazla daraltmayın.

### Pencere veya web sayfası kaydı

1. **Pencere / Web Sayfası Seç** düğmesine basın. Açık pencereler önizlemeleriyle listelenir; tarayıcılar **Web** etiketiyle işaretlenir.
2. Gerekirse **Yalnızca tarayıcılar** kutusunu işaretleyin veya arama alanıyla listeyi süzün; listeyi **Yenile** ile güncelleyin.
3. Web sayfası kaydı için sayfanın açık olduğu tarayıcı penceresini seçin.
4. **Üstten kırp** için **Sekme + adres** veya **+ Yer imleri** hazır değerlerini kullanın; önizlemede kırpılacak alan karartılır, kaydırıcıyla ince ayar yapın.
5. **Bu Pencereyi Kaydet** ile seçimi onaylayın.
6. Pencere taşınsa veya başka pencerelerin altında kalsa bile kayıt sürer; tarayıcıda sekme değiştirseniz de aynı pencereden devam eder.
7. Pencere simge durumuna küçültülürse son kare tekrarlanır; kayıttan önce pencereyi geri yükleyin.
8. Kayıt sırasında pencere yeniden boyutlandırılırsa görüntü en-boy oranı korunarak sığdırılır.
9. Doğrudan yakalamada siyah görüntü veren uygulamalarda ScreenCraft otomatik olarak ekrandan kırpma yöntemine geçer (pencere üstte görünür olmalıdır).
10. Çizim katmanı, imleç vurgusu, zoom ve ekran görüntüsü seçili pencereye göre çalışır.
11. Pencere seçimi yalnızca o oturum için geçerlidir; **Bölge Seç** veya **Tam ekrana dön** pencere modundan çıkar.

### Kaydı başlatma, duraklatma ve durdurma

| Eylem | Açıklama |
|---|---|
| Kaydı Başlat (F9) | Seçili kaynaklarla yeni kayıt oturumu başlatır. Durum: Başlatılıyor… › Kayıt Yapılıyor. |
| Duraklat / Devam Et (F10) | Kaydı geçici olarak durdurur veya sürdürür; duraklatılan süre videoya ve sese eklenmez. |
| Durdur (F11) | Oturumu kapatır, dosyayı sonlandırır (Kaydediliyor… › Tamamlandı). |
| Ekran Görüntüsü (F12) | O anki ekranın PNG görüntüsünü alır. |
| Timeline'da aç | Biten kaydı doğrudan Timeline'a ekler. |

> **Dikkat:** Dosya tamamen yazılmadan (Kaydediliyor… durumu bitmeden) uygulamayı kapatmayın. Kayıttan sonra videoyu baştan, ortadan ve sondan oynatarak kontrol edin.

---

## 5. FPS, Kalite ve Kayıt Profili

### FPS seçenekleri

| FPS | Kullanım önerisi | Dikkat edilmesi gereken |
|---|---|---|
| 10 | Sabit ekran, sunum, düşük hareketli içerik | Hareketler belirgin biçimde daha az akıcıdır |
| 15 | Basit eğitim/sunum kayıtları | Hızlı imleç ve animasyonlarda takılma hissi |
| 24 | Sinematik hareket, düşük/orta hareket | Masaüstünde 30 FPS kadar doğal görünmeyebilir |
| 30 | Genel kullanım ve eğitim videoları | Çoğu kullanıcı için önerilen başlangıç |
| 60 | Hızlı imleç, oyun, yüksek hareket | Daha fazla CPU/GPU yükü ve daha büyük dosya |

FPS, saniyede kaydedilen kare sayısıdır. Yüksek FPS tek başına daha net görüntü anlamına gelmez; hareketin daha sık örneklenmesini sağlar. Sistem bu hızı sürdüremezse kare atlama görülebilir.

### Kalite seçenekleri (CRF)

| Seçenek | CRF | Genel kullanım |
|---|---|---|
| Çok Yüksek | 16 | İnce yazı, grafik ve önemli arşiv kayıtları |
| Yüksek | 18 | Kaliteli genel kayıt — önerilen başlangıç |
| Orta | 23 | Dosya boyutunu azaltmak için dengeli seçenek |
| Düşük | 28 | Uzun kayıt ve depolama kısıtı olan durumlar |

> **Not:** Kayıtlar H.264 High profil, yuv420p, sabit kare hızı (CFR), iki saniyelik anahtar kare aralığı ve veryfast ön ayarıyla kodlanır; MP4 dosyaları hızlı başlatma (faststart) ile yazılır. CRF küçüldükçe kalite ve dosya boyutu artar; aynı CRF her içerikte aynı boyutu üretmez.

### Önerilen başlangıç profilleri

| Senaryo | FPS | Kalite |
|---|---|---|
| Eğitim / sunum | 30 | Yüksek (CRF 18) |
| Hareketi az masaüstü anlatımı | 24 veya 30 | Yüksek (18) veya Orta (23) |
| Hızlı imleç / oyun | 60 | Çok Yüksek (16) veya Yüksek (18) |
| Uzun kayıt | 30 | Orta (CRF 23) — yeterli disk alanı bırakın |

> **İpucu:** Kaliteyi küçük önizlemeye bakarak değerlendirmeyin; videoyu hedef çözünürlükte açın. Kare atlama varsa önce FPS'i düşürün, sonra kayıt alanını küçültün veya ağır uygulamaları kapatın.

---

## 6. Ses Kaynağı ve Senkronizasyon

| Kaynak | Açıklama |
|---|---|
| Mikrofon (dış ses) | Anlatımınızı veya bağlı harici ses girişini kaydeder. |
| Sistem sesi | Bilgisayardan çıkan sesi Windows WASAPI loopback ile yakalar. |
| Mikrofon + Sistem sesi | İki kaynağı eşzamanlı kaydedip dengeli biçimde birleştirir. |
| Ses › Etkin kapalı | Ses kaydı yapılmaz. |
| Örnekleme hızı | Sesin saniyedeki örnek sayısı (ör. 44.1 / 48 kHz). Aygıtın desteklediği değeri seçin. |

> **Not:** Mikrofon ve sistem sesi, kaydın duraklatmalar hariç geçen süresine hizalanır: sessiz boşluklar doldurulur, uzun paketler kırpılır, kayıt başlangıcından önceki ses örnekleri atılır. Böylece ses videodan önce başlamaz ve uzun kayıtlarda kayma önlenir.

### Senkronizasyonu korumak için

- Kayıttan önce mikrofon ve sistem sesi kaynaklarını belirleyin; doğru giriş aygıtını seçin.
- 20–30 saniyelik test kaydı alın.
- Konuşurken aynı anda ekranda görünür bir işaret (ör. tıklama) oluşturun.
- Oynatırken konuşma ile görüntü hareketinin aynı ana denk geldiğini kontrol edin.
- Kayıt sırasında ses aygıtını değiştirmeyin; değiştirmeniz gerekiyorsa yeni oturum başlatın.
- Sistem aşırı yükleniyorsa FPS'i veya kayıt alanını azaltın.

> **Dikkat:** Ses baştan itibaren sabit miktarda kayıksa başlangıç gecikmesi/aygıt davranışı; zaman ilerledikçe kayma artıyorsa örnekleme hızı veya sistem yükü incelenmelidir. Kaynak kombinasyonlarını ayrı ayrı deneyin.

---

## 7. Webcam ve PiP Katmanı

1. **Webcam › Etkin** kutusunu işaretleyin.
2. **Kamera İndeksi** listesinden kamerayı seçin (0 genellikle ilk kameradır; birden fazla kamera varsa 1, 2, 3 deneyin).
3. **Desteklenen Çözünürlükleri Bul** düğmesine basın ve sorgulama bitince uygun çözünürlüğü seçin.
4. **Canlı Webcam önizlemesi** ve deneme kaydıyla görüntüyü doğrulayın.

### PiP (küçük ekran) ayarları

| Ayar | Seçenekler |
|---|---|
| PiP (Küçük ekran) | Webcam görüntüsünü ekran kaydının üzerine küçük katman olarak ekler |
| PiP Boyutu | Küçük 160×90 · Orta 240×135 · Büyük 320×180 · Tam 480×270 |
| PiP Şekli | Dikdörtgen · Yuvarlak köşe · Daire |
| PiP Konumu | Kamera katmanının ekrandaki köşe/konumu |

> **İpucu:** Webcam katmanının sunum metinlerini, önemli düğmeleri veya altyazıları kapatmadığından emin olun. Anlatım kayıtlarında genellikle sağ alt köşe uygundur.

---

## 8. Çizim, İmleç Vurgusu ve Zoom

### Canlı çizim araçları

Çizim katmanı şeffaftır; yalnızca çizdikleriniz kayda işlenir. Araçlar ana penceredeki **Ekran Efektleri** kartında ve kayıt sırasında **Araç Panelinde** bulunur.

| Araç | Kullanım |
|---|---|
| Fare / Seçim | Çizim yapmaz; normal imleç kullanımına döner. |
| Serbest çizim | Yumuşatılmış el yazısı tarzında çizgi çizer. |
| Dikdörtgen | Sürükleyerek bir alanı çerçeveler. |
| Elips / Daire | Sürükleyerek elips çizer. |
| Ok | Yönlü ok ile bir kontrolü işaretler. |
| Çizgi | Düz çizgi çizer. |
| Metin | Tıklanan konuma kısa açıklama ekler. |
| Silgi | Üzerinden geçilen çizimleri siler. |
| Temizle | Tüm çizimleri kaldırır. |

### Renk şeridi ve kalınlık

Araç panelinde hazır renk kutucukları ve tıklanıp sürüklenebilen gökkuşağı renk şeridi bulunur; yanındaki kutucuk özel renk seçicisini açar. **Kalınlık** kaydırıcısıyla fırça boyutunu ayarlayın.

### İmleç vurgusu

**Ayarlar'daki İmleç Vurgusu** seçeneği imlecin çevresine dikkat çekici bir halka ekler. Renk (renk şeridinden) ve boyut ayarlanabilir. Çok büyük vurgu metinleri örtebileceği için orta boyuttan başlayın.

### Canlı zoom ve otomatik imleç takibi

| Ayar | Aralık / Açıklama |
|---|---|
| Canlı Zoom | 1× – 4×. 1× normal görünümdür; **Sıfırla (1×)** başlangıca döndürür |
| Otomatik imleç takipli zoom | Tıklayınca yumuşakça yakınlaşır, imleci takip eder, tıklama olmazsa uzaklaşır |
| Yakınlaşma seviyesi | 1.2× – 4× |
| Bekleyince uzaklaşma | 0.5 – 8 saniye |
| Yalnızca tıklayınca | Yakınlaşmayı sadece fare tıklamalarında tetikler |

> **Dikkat:** Zoom ayarlarını kayıt başlamadan önce yapın. Aşırı zoom izleyicinin ekranın genel bağlamını kaybetmesine neden olabilir.

---

## 9. Filigran ve Görsel Kimlik

1. **Ayarlar › Filigran (Watermark)** kartında **Filigran etkin** seçeneğini açın.
2. Metin alanına marka, kanal veya kaynak bilgisini yazın.
3. İsterseniz **Görsel Seç** ile PNG/JPG/BMP logo seçin (metin ve görsel birlikte kullanılabilir).
4. **Konum** listesinden yerini belirleyin ve **saydamlık** kaydırıcısını ayarlayın.
5. Kısa test kaydıyla okunabilirliği ve içeriği kapatmadığını kontrol edin.

> **Not:** **Temizle** seçili görsel filigranı kaldırır; metin filigranı için metin alanını boşaltın. Filigran görünür olmalı ama ana içeriğin önüne geçmemelidir.

---

## 10. Zamanlı Kayıt ve Kısayollar

### Zamanlı kayıt

1. **Ayarlar › Zamanlı Kayıt** kartında zamanlayıcıyı etkinleştirin.
2. Başlangıç ve bitiş saatlerini 24 saat biçiminde (SS:DD) girin.
3. **Zamanlayıcıyı Ayarla** düğmesine basın; durum bilgisinde bekleme süresini kontrol edin.
4. Belirlenen saatte kayıt otomatik başlar ve bitiş saatinde durur.

> **Dikkat:** Geçmişte kalan saatler bir sonraki gün için yorumlanabilir. Bilgisayar uykuya geçerse, kapanırsa veya uygulama kapatılırsa zamanlanmış kayıt gerçekleşmez ("Zamanlanmış kayıt zamanı geçti, iptal edildi.").

### Global klavye kısayolları

| Eylem | Varsayılan tuş |
|---|---|
| Kayıt Başlat | F9 |
| Duraklat / Devam | F10 |
| Durdur | F11 |
| Ekran Görüntüsü | F12 |
| Çizim Modu Aç/Kapat | Varsayılan atama yok |

1. **Ayarlar › Kısayol Tuşları** bölümünde eylemin yanındaki **değiştir** düğmesine tıklayın.
2. Atamak istediğiniz tuşa basın (Ctrl, Shift, Alt ile birleştirilebilir).
3. **Uygula** ile kaydedin; **Temizle** kısayolu kaldırır.

> **İpucu:** Bazı tuşlar işletim sistemi veya başka uygulamalarca kullanılıyor olabilir. Atamadan sonra kısayolu uygulama odaktayken ve arka plandayken deneyin.

---

## 11. Canlı Yayın (RTMP)

**Ayarlar › Canlı Yayın** kartından ekran kaydınızı aynı anda bir yayın platformuna aktarabilirsiniz.

1. Platformu seçin: YouTube, Twitch, Facebook veya Özel. Sunucu adresi otomatik dolar; Özel için `rtmp://` veya `rtmps://` adresini girin.
2. Platformun yayın panelinden aldığınız yayın anahtarını (stream key) girin.
3. Çözünürlüğü (Kaynak / 480p / 720p / 1080p) ve bitrate değerini seçin.
4. **Yayını Başlat** düğmesine basın — ya da "Kayıt başlayınca canlı yayın da başlasın" kutusunu işaretleyip normal kayıt düğmesini, kısayolu veya zamanlayıcıyı kullanın.
5. Bitirmek için **Yayını ve Kaydı Durdur** düğmesine basın.

| Platform | Sunucu | Önerilen bitrate |
|---|---|---|
| YouTube | `rtmp://a.rtmp.youtube.com/live2` | 720p ≈ 4500 kbps · 1080p ≈ 6000–9000 kbps |
| Twitch | `rtmp://live.twitch.tv/app` | Platform önerilerine göre |
| Facebook | `rtmps://live-api-s.facebook.com:443/rtmp` | Platform önerilerine göre |
| Özel | Elle girilir | — |

- Yayın sırasında kayıt da dosyaya alınır; kaydı durdurunca yayın da biter.
- Sunucuya bağlanılamazsa kayıt başlamaz ve hata gösterilir; yayın sırasında bağlantı koparsa kayıt devam eder, uyarı görünür.
- Yayın sesi doğrudan mikrofon aygıtından alınır; mikrofon sustur düğmesi yalnızca kayıt dosyasını etkiler.
- Duraklatma yayını dondurur. Kare hızı ve atlanan kare sayısı kartta görünür; atlanan kare sürekli artıyorsa bitrate veya çözünürlüğü düşürün.

> **Önemli:** Yayın anahtarı varsayılan olarak diske yazılmaz. "Anahtarı bu bilgisayarda hatırla" işaretlenirse ayar dosyasına düz metin olarak kaydedilir; paylaşılan bilgisayarlarda bu seçeneği kullanmayın.

---

## 12. Video Düzenleme

Düzenleme modülünde **Kırp**, **Birleştir**, **Dönüştür** ve **GörseldenVideo** sekmeleri bulunur. Tüm video işlemleri FFmpeg gerektirir. Kaynak olarak MP4, AVI, MKV, MOV, WebM, M4V, FLV ve WMV dosyaları seçilebilir.

### Video kırpma

1. **Kırp** sekmesinde **Kaynak Video** alanından dosyayı seçin.
2. **Süreyi Oku** ile toplam süreyi görüntüleyin.
3. Başlangıç ve bitiş değerlerini saniye olarak girin (ör. 12.5 = 12,5 saniye). Bitiş başlangıçtan büyük olmalı ve dosya süresini aşmamalıdır.
4. **Kırp ve Kaydet** ile çıktı dosyasının adını ve konumunu seçin.
5. Oluşan videoyu oynatarak kontrol edin.

### Video birleştirme

1. **Birleştir** sekmesinde **Çoklu Dosya Ekle** ile videoları seçin.
2. Sıralamayı kontrol edin (üstteki video önce gelir); **Yukarı / Aşağı** ile sırayı değiştirin.
3. **Seçileni Kaldır** veya **Listeyi Temizle** ile listeyi düzenleyin.
4. **Birleştir ve Kaydet** ile çıktı dosyasını belirleyin.

> **Not:** Farklı codec, çözünürlük, kare hızı veya ses yapısındaki videolar otomatik olarak ortak biçime getirilir; sesi olmayan videolara sessizlik eklenir. Yine de birleştirme sonrasında geçişleri kontrol edin.

### Biçim dönüştürme

1. **Dönüştür** sekmesinde kaynak videoyu seçin.
2. Hedef biçimi seçin: MP4, AVI, MKV, MOV, GIF, WebM veya yalnızca ses için MP3, WAV.
3. **Dönüştür ve Kaydet** ile çıktı yolunu belirleyin ve dosyayı hedef oynatıcıda test edin.

> **Dikkat:** Dosya uzantısını elle değiştirmek gerçek dönüşüm değildir; dönüştürmeyi her zaman uygulama üzerinden yapın.

---

## 13. Görselden Video Üretme

### Görsel ekleme ve sıralama

1. **GörseldenVideo** sekmesinde **Görsel Ekle** ile PNG, JPG/JPEG, BMP veya WebP görselleri ekleyin.
2. **Görsel Sırası & Süreler** listesinde sıra videodaki gösterim sırasını belirler.
3. Her görselin süresini ayrı ayrı veya **varsayılan süre** alanından toplu ayarlayın.

### Görsel efektleri

Her görselin yanındaki **efekt** düğmesi o görsele özel **Efekt ve Filtre Ayarları** penceresini açar; değişiklikler **Canlı Önizlemede** anında görünür.

| Grup | Denetimler |
|---|---|
| Renk & Işık | Parlaklık, kontrast, doygunluk, gama ve ton (hue). |
| Filtreler (FX) | Bulanıklık, siyah-beyaz, sepya, kırmızı/mavi filtre, vignette, keskinleştirme, renkleri ters çevirme. |
| Dönüşüm | Yatay ayna, dikey çevirme, 90° döndürme, fade giriş/çıkış süreleri. |
| Tüm Efektleri Sıfırla | Görselin tüm efektlerini varsayılana döndürür. |

### Video oluşturma

1. **Çıktı Ayarlarından** çözünürlüğü seçin: 1920×1080, 1280×720, 854×480 veya Özel.
2. Çıktı dosyası konumunu belirleyin.
3. **Video Oluştur** düğmesine basın; işlem bitince "Video başarıyla oluşturuldu!" bildirimi gösterilir.
4. Dosyayı açıp her görselin süresini, efektini ve geçişini kontrol edin.

---

## 14. Ses Editörü

Ses Editörü **Kırp**, **Böl**, **Dönüştür**, **Birleştir** ve **Efektler** sekmelerinden oluşur. Desteklenen biçimler: MP3, WAV, OGG, AAC, FLAC, M4A, WMA.

| Sekme | Kullanım |
|---|---|
| Kırp | Kaynak seçin › Süreyi Oku › başlangıç/bitiş saniyesi › Kırp ve Kaydet. |
| Böl | Bölme noktasını saniye olarak girin › Böl ve Kaydet. İkinci parça aynı adın sonuna `_2` eklenerek oluşturulur. Nokta sıfırdan büyük, süreden küçük olmalıdır. |
| Dönüştür | Hedef biçimi ve bit hızını seçin (kayıplı biçimlerde 128–320 kbps). WAV/FLAC gibi kayıpsız biçimlerde bit hızı uygulanmaz. |
| Birleştir | Dosyaları listeye ekleyin, sıralayın, Birleştir ve Kaydet. Örnekleme hızı/kanal sayısı farklıysa dönüştürme gerekebilir. |
| Efektler | Dalga formu ile dosyayı görüntüleyip efekt uygulayın (aşağıdaki tablo). |

### Efekt grupları

| Grup | İçerik |
|---|---|
| Profesyonel İyileştirmeler | Normalizasyon, gürültü temizleme, kompresör, sessizlik silme, stereo dönüşüm |
| Ekolayzer & Filtreler | Bas, tiz, yüksek geçiren (high-pass), alçak geçiren (low-pass), pan |
| Vokal & Karaoke | Vokal silici (karaoke altyapısı) |
| Modülasyon Efektleri | Koro (chorus), flanger, tremolo, vibrato |
| Yaratıcı & Eğlenceli (FX) | Ses tonu (pitch), hız, yankı, tersine çevirme |
| Geçişler (Fade) | Fade in ve fade out (saniye) |

- **Önizle:** efektli sesin ilk 45 saniyesini çalar; durdurma düğmesiyle kesilir.
- **Efektleri Uygula & Kaydet:** efektleri uygular ve kayıt konumu sorar. Toplu işlemde her dosyaya `_FX` soneki eklenir.
- **Tüm Efektleri Sıfırla:** tüm ayarları varsayılana döndürür.
- Bir efekt FFmpeg sürümünüzde çalışmazsa önizleme onu atlar ve adını durum satırında gösterir.

> **İpucu:** Önce tek bir efekt uygulayıp önizleyin; ağır efektleri üst üste kullanmak sesi yapaylaştırır. Orijinali korumak için çıktıyı farklı adla kaydedin.

---

## Video İndir (YouTube ve benzeri siteler)

Sol menüden **Video İndir** sayfasını açın. Yalnızca indirme hakkınız olan içerikleri indirin; sitelerin kullanım koşullarına uyun.

1. İlk kullanımda **yt-dlp'yi kur** düğmesine basın (`%USERPROFILE%\.screencraft\bin` içine indirilir).
2. YouTube için Deno kurun: `winget install DenoLand.Deno`, sonra uygulamayı yeniden açın.
3. Bağlantıyı yapıştırın. **Bilgi Al** başlığı ve mevcut kaliteleri gösterir.
4. Kaliteyi seçin (En iyi, 2160p–240p, MP3, M4A) ve **İndir**'e basın.
5. **Timeline'a ekle** ile video ana kanalın, ses ise ses kanalının sonuna eklenir. İsterseniz otomatik ekleme kutusunu işaretleyin.

İndirme hata verirse önce **yt-dlp'yi güncelle** düğmesini kullanın. Dosyalar varsayılan olarak çıktı klasöründeki `Indirilenler` alt klasörüne kaydedilir.

---

## 15. Timeline: Kurgu Alanını Tanıma

Timeline; ortada önizleme, altta zaman cetveli ve şeritler (ana video, V2–V4 üst katmanları, ses, metin ve şekil satırları), sağda ise seçili öğenin denetçi panelinden oluşur.

### Medya ekleme

**Video Ekle**, **Ses Ekle**, **Metin Ekle**, **Şekil/Görsel** ve **Geçiş** komutlarıyla öğeleri projeye alın. Eklenen öğeler timeline'da klip olarak görünür; seçtiğinizde sağ panel o öğenin özelliklerini gösterir.

### Medya Kütüphanesi

- Sağ paneldeki **Kütüphane** sekmesinden açılır; **Medya İçe Aktar** ile video, ses ve görsel eklenir ya da dosyalar pencereye sürüklenip bırakılır.
- Timeline'a eklenen video ve sesler otomatik olarak kütüphaneye girer.
- Her öğede küçük resim, tür, süre ve timeline'da kaç yerde kullanıldığı görünür; filtre ve arama kutusuyla süzülür.
- **Ekle** (veya küçük resme çift tıklama) videoyu/sesi timeline'ın sonuna ekler; görsel için şekil/görsel penceresi açılır.
- **Kaldır** yalnızca kütüphaneden çıkarır, diskteki dosyayı silmez. Dosya taşınmışsa "Dosya bulunamadı" uyarısı görünür.

### Önizleme

| Denetim | İşlev |
|---|---|
| Oynat / Duraklat / Durdur | Kurguyu oynatma kafasından itibaren önizler. |
| Küçük / Orta / Büyük | Önizleme boyutunu seçer (16:9, pencere yüksekliğine göre büyür). |
| Tam ekran | Önizlemeyi tam ekranda gösterir. |
| ⚡ PROXY etiketi | Önizlemenin proxy dosyalarından üretildiğini gösterir. |

### Seçme, taşıma ve kırpma

- Klibe tıklayarak seçin; yatay sürükleyerek zamanını değiştirin.
- Klip kenarlarındaki tutamaçlarla görünür başlangıç/bitiş aralığını kırpın.
- Zaman cetvelini yakınlaştırarak kısa kesmelerde hassas çalışın; uzaklaştırarak tüm projeyi görün.
- İşlem yapmadan önce oynatma kafasının (playhead) doğru yerde olduğunu kontrol edin.

---

## 16. Klip, Katman ve Ses Düzenleme

### Kesme ve bölme

Oynatma kafasını kesim noktasına getirin, klibi seçin ve **Böl** komutunu kullanın ("Seçili öğe oynatma kafasından bölündü."). Gereksiz parçayı silmeden önce doğru klibin seçili olduğundan emin olun.

### Klip özellikleri (sağ panel)

| Bölüm | İçerik |
|---|---|
| Zaman, Kırpma ve Hız | Başlangıç zamanı, kırpma aralığı ve oynatma hızı. Hız süreyi değiştirir; çakışma/boşluk kontrol edin. |
| Efekt & Filtre | Parlaklık, kontrast, doygunluk, gama, ton, bulanıklık, S/B, sepya, filtreler, vignette, keskinleştirme, ters çevirme, ayna, döndürme, fade. |
| Renk Düzenleme | Profesyonel renk paneli (Bölüm 17). |
| Sesi Aç / Sesi Kapat | Klip sesini dışa aktarmada kapatır veya yeniden açar. |
| Sesi Ayır | Klibin sesini ayrı bir ses parçasına çıkarır. |
| Sil | Klibi kaldırır (Ripple durumuna göre boşluk kapanır veya kalır). |

### Çok katmanlı video (V2, V3, V4)

- **Üst Katman** düğmesi seçilen videoyu oynatma kafasından başlayarak ilk boş katmana ekler.
- Katman klipleri kendi satırında sürüklenir, kenarlarından kırpılır; başka bir katman satırına bırakılırsa o katmana geçer. Aynı katmanda klipler çakışmaz.
- Önizlemede seçili katmanı sürükleyerek konumlandırın, sağ alt köşedeki kareden boyutlandırın.
- Sağ panelde yatay/dikey konum %, boyut %, opaklık %, köşe/orta/tam ekran kısayolları bulunur.

> **Not:** Katmanlar ana videonun bittiği anda kesilir; metin ve şekiller ana videoya işlendiği için katmanların altında kalır. Katman sesi önizlemede çalmaz, yalnızca dışa aktarmada ana sesle karışır.

### Çok satırlı metin ve şekil katmanları

- Metinler T1–T4, şekil/görseller S1–S4 satırlarında durur; yeni öğe, zamanı çakışmayan ilk boş satıra eklenir.
- Bir metni veya şekli sürükleyip başka bir satıra bırakarak katmanını değiştirebilirsiniz (video katmanlarındaki gibi); yatay sürükleme zamanını, kenarlar süresini değiştirir.
- Üst satır (T1 / S1) önizlemede ve dışa aktarmada üstte çizilir; böylece birbirini örten öğelerin sırasını belirlersiniz.
- Eski proje dosyaları açılırken tüm öğeler ilk satıra yerleşir.
- **Katmanlar: Metin / Şekil / Video** düğmeleri (timeline'ın üstünde) ilgili satır grubunu aşağı doğru açar veya kapatır. Kapalıyken grup tek satır olarak görünür ve altındaki alan küçülür; kapalı grupta sürükleyerek katman değiştirilemez.
- **Önizlemede konumlandırma:** Önizleme üzerinde bir metne, şekle veya üst video katmanına tıklayarak seçin; seçili metin ya da şekli fareyle sürükleyip konumlandırın. Şekil/görselin sağ alt köşesindeki kareden boyutlandırabilirsiniz (çizgide yalnızca uzunluk). Konum, sağ paneldeki X/Y değerleriyle de ayarlanabilir.

### Şekil ve görsel katmanları

**Yeni Şekil / Görsel Ekle** ile Dikdörtgen, Daire, Çizgi veya Görsel varlığı ekleyin. Konum (px), boyut, renk, kalınlık, opaklık ve başlangıç/bitiş zamanını **Varlık Düzenle** penceresinden ayarlayın.

### Ses parçası özellikleri ve efektleri

| Denetim | Açıklama |
|---|---|
| Ses seviyesi | %0–%400 kaydırıcı veya yüzde girişi; −10% / +10% / %100 / Sessiz düğmeleri |
| Gürültü temizleme | Güç ayarlı arka plan gürültüsü azaltma (Denoise) |
| Normalize / Kompresör | Ses seviyesini dengeler, dinamiği sıkıştırır |
| Sessiz bölümleri sil | Uzun sessizlikleri çıkarır |
| Vokal azalt (karaoke) | Merkezdeki vokali azaltır |
| Yankı, Tersine çevir | Yaratıcı efektler |
| Bas / Tiz, Alçak/Yüksek kesme | Ton ayarı ve uğultu temizliği |
| Ton (pitch), Sol-sağ denge, Fade | Ses tonu, stereo konum, giriş/çıkış solması |

**Efektli dinle** kırpılmış parçayı efektlerle önizler; **Efektleri sıfırla** hepsini kapatır. Efektler projeye kaydedilir, dışa aktarmada uygulanır ve parça bölünürse kopyalanır.

---

## 17. Renk Düzenleme Paneli

Timeline'da bir klip seçin ve sağ panelde **Renk Düzenleme**'yi açın. Ayarlar projeyle kaydedilir ve dışa aktarmada aynı filtreler uygulanır.

### Hazır görünümler

| Görünüm | Etki |
|---|---|
| Sıfırla | Tüm renk ayarlarını kaldırır. |
| Sıcak | Turuncuya kayan sıcak tonlar. |
| Soğuk | Maviye kayan soğuk tonlar. |
| Sinematik | Film benzeri kontrast ve renk. |
| Canlı | Daha doygun ve parlak renkler. |
| Soluk Film | Düşük kontrastlı, nostaljik görünüm. |
| Yüksek Kontrast | Belirgin gölge ve vurgular. |
| Siyah-Beyaz | Renksiz görüntü. |

### Ayar grupları

| Grup | Denetimler |
|---|---|
| Histogram | Önizleme karesinin RGB dağılımı canlı gösterilir |
| Işık | Parlaklık, kontrast, gama, gölgeler, vurgular, siyah noktası, beyaz noktası |
| Renk | Sıcaklık, renk tonu (tint), doygunluk, canlılık (vibrance), ton (hue) |
| RGB Kanalları | Kırmızı / yeşil / mavi kazancı |
| Renk Dengesi | Gölge / orta ton / vurgu için ayrı R-G-B kaydırıcıları |
| Eğri Ön Ayarı | Hafif/güçlü S-eğrisi, doğrusal kontrast, aydınlat, koyulaştır, vintage, çapraz işlem |
| 3B LUT | `.cube`, `.3dl`, `.dat`, `.m3d` dosyası (diğer ayarlardan sonra uygulanır) |
| Orijinali göster | Önce / sonra karşılaştırması |

---

## 18. Proxy Video

Proxy, ağır (4K veya yüksek bit hızlı) videoların 360p / 540p / 720p çözünürlüklü, sık anahtar kareli kopyasıdır. Önizleme ve sarma belirgin şekilde hızlanır.

1. Üst araç şeridindeki **Proxy** düğmesine basarak **Proxy Video** penceresini açın.
2. Proxy yüksekliğini seçin ve **Tümü İçin Oluştur** ile üretimi başlatın (ya da "Otomatik üret"i açın).
3. Önizlemede **proxy kullan** seçeneğini açın; önizlemede ⚡ PROXY etiketi görünür.
4. Gerekirse **Önbelleği Temizle** ile proxy dosyalarını silin.

> **Önemli:** Dışa aktarma her zaman orijinal dosyalarla, tam kalitede yapılır. Önizleme sesi de orijinal dosyadan çalınır. Kaynak dosya değişirse proxy yenilenir; kaynak zaten seçilen yükseklikten küçükse proxy gerekmez.

---

## 19. Metin, Altyazı ve Animasyonlar

| Komut | İşlev |
|---|---|
| Yeni Metin Ekle | Serbest metin katmanı ekler; zaman ve süre girilir. |
| Alt Yazı Ekle | Altta ortalı, kalın, kenarlıklı, yarı saydam kutulu altyazı ekler. Sonraki altyazılar aynı stilde açılır. |
| SRT Aç | `.srt` / `.vtt` dosyasındaki tüm altyazıları ekler (eski Türkçe kodlamalar da okunur). Seçili video klip varsa zamanlar klip başlangıcına göre kaydırılır. |
| SRT Kaydet | Timeline'daki altyazıları `.srt` dosyası olarak dışa aktarır. |
| Bu stili tüm alt yazılara uygula | Seçili altyazının biçimini diğerlerine yayar. |
| Ayrıntılı Düzenle | Tüm biçim ayarlarını içeren metin penceresini açar. |

### Metin penceresi grupları

Pencerede metin kutusu ve **Canlı Önizleme** hep görünür; ayarlar açılır-kapanır gruplardadır (**Tümünü aç / Tümünü kapat**).

| Grup | Ayarlar |
|---|---|
| Hazır Stiller | Normal · Alt yazı · Başlık |
| Yazı Tipi ve Renk | Arial, Segoe UI, Calibri, Verdana, Tahoma, Times New Roman, Georgia, Trebuchet MS, Impact, Comic Sans MS, Consolas, Courier New; kalın/italik, boyut, sol/orta/sağ hizalama, renk, opaklık |
| Kenarlık ve Gölge | Kenarlık kalınlığı ve rengi, gölge |
| Arka Plan Kutusu | Kutu rengi ve opaklığı |
| Animasyon ve Vurgulama | Giriş/çıkış animasyonu, süre, kelime vurgulama |
| Konum ve Taşma | Üst / Orta / Alt hızlı konum, "Ekrandan taşmasın" seçeneği |
| Süre ve Tür | Başlangıç, süre, metin/altyazı türü |

> **Not:** "Ekrandan taşmasın" açıkken uzun metin otomatik satırlara bölünür, gerekirse küçültülür ve kare sınırlarına kaydırılır. Konum 1920×1080 referansına göredir; farklı çözünürlükte dışa aktarırken otomatik ölçeklenir.

### Animasyonlar ve kelime vurgulama

- **Giriş:** Belirme (solma), Kayma (alttan/üstten/soldan/sağdan), Yazılıyormuş gibi (daktilo).
- **Çıkış:** Solarak çık. **Süre:** animasyon süresi — kısa metinlerde uzun animasyon kullanmayın.
- **Kelime vurgulama:** "Birikimli" modunda okunan kelimeler renkli kalır; "Yalnızca okunan kelime" modunda kelimeler tek tek yanar. Daktilo animasyonuyla birlikte kullanılmaz.
- Önizleme pencerede döngüyle oynar; dışa aktarılan videoda aynı sonuç elde edilir.

---

## 20. Geçişler, Mıknatıs, Ripple ve Geçmiş

### Geçiş efektleri

İki klip arasına **Geçiş** komutuyla efekt ekleyin. **Geçiş Efekti Seç** penceresinde efekt ve **Geçiş Süresi** belirlenir; **Sıfırla (Cut)** geçişi kaldırır. Kullanılabilir 38 geçiş:

| Geçiş | Etki | Geçiş | Etki |
|---|---|---|---|
| Cut | Doğrudan kesim | Fade | Kararma ve açılma |
| Dissolve | Çözülerek birleşme | Wipe Left/Right | Soldan/sağdan açılma |
| Wipe Up/Down | Alttan/üstten açılma | Zoom In | Yakınlaşarak geçiş |
| Jump Cut | Anlık kesme | Light Leak | Işık sızması |
| Glitch | Piksel parçalanması | Paper Tear | Köşeden çapraz açılma |
| Wormhole | Dairesel girdap | Warp Slice | Yatay dilimleme |
| Flash | Flaşlı kararma | Cross Dissolve | Yumuşak çapraz |
| Circle Crop | Daire kırpma | Push Left/Right | Yandan itme |
| Push Up/Down | Dikey itme | Circle Open/Close | Daire açılma/kapanma |
| Vertical Open/Close | Dikey çizgiden açılma/kapanma | Horizontal Open/Close | Yatay çizgiden açılma/kapanma |
| Diagonal (3 yön) | Çapraz açılma | Blur | Bulanıklaşarak geçiş |
| Gray Fade | Gri tonlarla solma | Squeeze H/V | Yatay/dikey sıkışma |
| Distance | Derinlik hissi | Rectangle Crop | Dikdörtgen açılma |
| Vertical/Horizontal Slice | Dilimlerle geçiş | | |

### Mıknatıs (Snap)

Mıknatıs açıkken klipler, sesler, metinler ve katmanlar diğer öğelerin kenarlarına, oynatma kafasına ve başlangıca yapışır; sarı kılavuz çizgisi yapışma noktasını gösterir. Serbest yerleşim için kapatın.

### Ripple silme

Ripple silme açıkken silinen öğenin arkasındaki her şey (klipler, sesler, metinler, katmanlar) boşluğu kapatacak şekilde sola kayar; çakışan ses parçaları bölünerek senkron korunur. Kapalıyken boşluk kalır.

### Geri al / yinele

| Kısayol | İşlev |
|---|---|
| Ctrl+Z | Geri al |
| Ctrl+Y veya Ctrl+Shift+Z | Yinele |
| Delete | Seçili öğeyi sil |

> **Not:** Silme, kırpma, taşıma, bölme, metin ve geçiş değişiklikleri son 100 adıma kadar geri alınabilir. Bir yazı kutusuna yazarken bu kısayollar metin düzenleme için çalışır.

---

## 21. Proje Kaydetme, Açma ve Kurtarma

| Komut | Açıklama |
|---|---|
| Proje Kaydet (Ctrl+S) | Klipler, kırpmalar, hız, efektler, renk ayarları, geçişler, metinler, şekil/görseller, katmanlar, ses parçaları, kütüphane, dışa aktarma çözünürlüğü ve zoom `.aptproj` olarak saklanır. |
| Farklı Kaydet (Ctrl+Shift+S) | Büyük değişikliklerden önce önceki sürümü korumak için kullanın. |
| Proje Aç (Ctrl+O) | Projeyi kaldığı gibi açar. Medya taşınmış/silinmişse uyarı verir. |
| Yeni | Boş proje başlatır. |

### Kaydedilmemiş değişiklik uyarısı

Başka proje açarken veya uygulamayı kapatırken kaydedilmemiş değişiklik varsa **Kaydet ve Aç / Kaydet ve Çık**, **Kaydetmeden devam et** ve **İptal** seçenekleri sunulur. Emin değilseniz **İptal**'i seçip önce kaydedin.

### Otomatik kurtarma

Kaydedilmemiş değişiklikler 30 saniyede bir kurtarma dosyasına yazılır. Uygulama beklenmedik şekilde kapanırsa sonraki açılışta **Geri Yükle / Sil** sorulur ("Kurtarılan Timeline"). Kendi proje dosyanız otomatik kayıtla değiştirilmez.

> **Dikkat:** Otomatik kurtarma asıl proje dosyasının yerine geçmez; önemli çalışmaları düzenli olarak elle kaydedin.

---

## 22. Dışa Aktarma ve Kalite Kontrol

Üst araç şeridindeki **Dışa Aktar** komutu **Dışa Aktarma Ayarları** penceresini açar. Çözünürlüğü seçin, çıktı dosyasını (MP4 veya MKV) belirleyin ve **Dışa Aktar**'a basın.

| Çözünürlük seçeneği | Kullanım |
|---|---|
| Orijinal (kaynak boyutu) | Kaynak videonun boyutunu korur |
| 3840 × 2160 (4K UHD) | Yüksek çözünürlüklü arşiv / büyük ekran |
| 1920 × 1080 (Full HD) | Genel yayın ve YouTube için önerilen |
| 1280 × 720 (HD) | Daha küçük dosya, hızlı paylaşım |
| 854 × 480 (SD) | Düşük bant genişliği |
| 640 × 360 (360p) | Taslak / hızlı önizleme |

> **Not:** Klipler arasındaki ve baştaki boşluklar siyah/sessiz parça olarak korunur; ses, metin ve şekil zamanları kaymaz. Katmanlar ana videonun üzerine konum, boyut, opaklık, efekt ve hızlarıyla bindirilir.

### Dışa aktarma öncesi

- [ ] Projeyi kaydedin.
- [ ] Eksik medya uyarısı olmadığını kontrol edin.
- [ ] Timeline'ı baştan sona önizleyin.
- [ ] Ses kliplerinin seviyesini ve zamanlamasını kontrol edin.
- [ ] Metinlerin güvenli alanda ve altyazıların okunabilir olduğunu doğrulayın.
- [ ] Çıktı klasöründe yeterli boş alan bırakın.

### Dışa aktarma sonrası

- [ ] Dosyanın oluştuğunu ve boyutunun sıfır olmadığını kontrol edin.
- [ ] Videoyu farklı bir oynatıcıda açın.
- [ ] İlk 10 saniyeyi, yoğun hareketli bir bölümü ve son 10 saniyeyi izleyin.
- [ ] Ses-video senkronunu başta ve sonda kontrol edin.
- [ ] Siyah kare, eksik katman, kesilmiş yazı veya sessizlik olup olmadığını inceleyin.

---

## 23. PDF Anlatım

PDF Anlatım modülü bir PDF üzerinden ders anlatmak içindir. Anlatımı kaydetmek için Kayıt modülünden ekran kaydını başlatmanız yeterlidir.

> **Önemli:** Modülün çalışması için `pdfium.dll` dosyası (pdfium-binaries, pdfium-win-x64) `ScreenCraft.exe` ile aynı klasörde bulunmalıdır.

### Açma ve gezinme

- **PDF Aç** veya dosyayı pencereye sürükleyip bırakın.
- **PDF'ı Kapat** açık belgeyi kapatır; ardından **PDF Aç** ile başka bir PDF açabilirsiniz. PDF üzerinde çizim varsa kapatmadan önce onay istenir (kaydetmediğiniz çizimler kaybolur; beyaz tahta çizimleri korunur).
- **Sayfa değiştirme:** ← / →, PgUp / PgDn, Boşluk, Home / End, sayı kutusu veya küçük resim paneli. "Sayfaya sığdır" modunda fare tekerleği sayfa değiştirir.
- **Yakınlaştırma:** + / − düğmeleri, Ctrl+tekerlek, Ctrl+0 (genişliğe sığdır); **Kaydır** aracıyla (V) sürükleyerek gezinin.

### Anlatım araçları

| Araç (kısayol) | Kullanım |
|---|---|
| Kaydır (V) | Sayfayı sürükleyerek gezinir. |
| Kalem (P) | Serbest çizim. |
| Vurgulayıcı (H) | Yarı saydam fosforlu kalem. |
| Çizgi (I) | Düz çizgi. |
| Ok (A) | Yönlü ok. |
| Dikdörtgen (R) | Çerçeve. |
| Elips (O) | Daire/elips. |
| Metin (T) | Sayfaya yazı ekler. |
| Silgi (E) | Çizimleri siler. |
| Lazer işaretçi (L) | Kalıcı iz bırakmadan işaret eder. |
| Spot ışığı (S) | Sayfanın bir bölümünü aydınlatır; tekerlekle boyut ayarlanır. |

### Ders özellikleri

| Özellik | Açıklama |
|---|---|
| Beyaz tahta | PDF yerine boş beyaz, siyah veya yeşil tahta açar. |
| Odak modu | Yalnızca araç şeridi kalır; Esc ile çıkılır. |
| Ders sayacı | Araç şeridinde anlatım süresini gösterir. |
| Geri al / yinele | Ctrl+Z / Ctrl+Y. Çizimler sayfaya bağlıdır; Del geçerli sayfayı temizler. |
| Çizimli PDF | Tüm sayfaları çizimleriyle (görüntü tabanlı) PDF olarak kaydeder. |
| PNG | Geçerli sayfayı çizimleriyle PNG olarak kaydeder. |

> **İpucu:** Kaydetmeden önce çıktıyı tekrar açıp işaretlerin doğru konumda olduğunu kontrol edin. Çok sayfalı belgelerde doğru sayfada olduğunuzdan emin olun.

---

## 24. Yapay Zeka ile Görsel ve Video Üretimi

Yapay Zeka modülü, yazdığınız bir istemden (prompt) görsel veya video üretir ve sonucu tek tıkla Timeline'a, Medya Kütüphanesi'ne ya da Görselden Video listesine aktarır. GPT, Gemini, Grok, FLUX, Runway, Kling gibi ücretli ve ücretsiz çok sayıda araç hazır gelir; listede olmayan bir aracı kod değiştirmeden siz ekleyebilirsiniz.

### Ekran düzeni

| Bölüm | İçerik |
|---|---|
| 1. Ne üretilecek? | Görsel veya Video seçimi, prompt, stil düğmeleri, negatif prompt, boyut/oran, video süresi ve tohum (seed). |
| 2. Yapay zeka aracı | Arama kutusu, fiyat filtresi, **Uygulama içinden (API)** ve **Web sitesinde** grupları; araç ekleme, düzenleme, dışa/içe aktarma. |
| 3. Üret | Seçili aracın bilgileri, model seçimi, API anahtarı ve **Üret / İptal** düğmeleri; ilerleme durumu. |
| 4. Sonuçlar | Üretilen dosyaların küçük resimleri ve içe aktarma düğmeleri. |

### Hızlı başlangıç (anahtarsız, ücretsiz)

1. Sol menüden **Yapay Zeka** modülünü açın ve **Görsel**'i seçin.
2. **Prompt** alanına ne görmek istediğinizi yazın; örneğin "Gün batımında deniz kenarında modern beyaz bir villa, geniş cam cephe".
3. İsterseniz **Stil ekle** düğmelerinden birini (Fotogerçekçi, Mimari, 3D render…) tıklayın; stil metni prompt'un sonuna eklenir.
4. **Boyut** bölümünden oranı seçin (1:1, 16:9, 9:16, 4:3, 3:4, 21:9) ya da genişlik/yüksekliği elle girin.
5. Araç listesinden **Pollinations (Flux)**'u seçin; anahtar gerektirmez.
6. **Görsel Üret** düğmesine basın. Sonuç **4. Sonuçlar** bölümünde belirir ve **Çıktı klasörü › AI** içine kaydedilir.
7. **Timeline'a ekle** ile görseli kurguya alın.

### Prompt yazma ipuçları

- Konu + ortam + ışık + kamera/stil sırasıyla yazın: "ahşap cepheli dağ evi, karlı orman, altın saat ışığı, geniş açı, fotogerçekçi".
- İstemediklerinizi **Negatif prompt** alanına yazın (bulanık, yazı, filigran…). Bu alanı destekleyen araçlara gönderilir; desteklemeyenlerde yok sayılır.
- Aynı sonucu yeniden almak için **Tohum (seed)** alanına bir sayı girin; boş bırakırsanız her üretim farklı olur.
- Geçmiş listesi son 25 prompt'u saklar; **Prompt'u kullan** düğmesi bir sonucun prompt'unu yeniden alana getirir.
- Video araçlarında hareketi de tarif edin: "kamera yavaşça sağa kayar, perdeler rüzgârda dalgalanır".

### İki çalışma şekli

| | Uygulama içinden (API) | Web sitesinde |
|---|---|---|
| Nasıl çalışır? | Uygulama aracın API'sine istek gönderir, sonucu indirip kaydeder. | Aracın sitesi açılır, prompt panoya kopyalanır; siz sitede üretip indirirsiniz. |
| Gerekenler | Çoğunlukla API anahtarı (Pollinations ve yerel araçlar hariç). | Tarayıcıda o sitenin hesabı. |
| İçe aktarma | Otomatik: sonuç doğrudan listeye gelir. | İndirilenler klasörü izlenir; yeni dosya listede belirir. |
| Örnekler | OpenAI GPT Image, Gemini, Grok, Stability, FLUX, Runway, Luma, Hailuo, Replicate, fal.ai | ChatGPT, Gemini, Midjourney, Leonardo, Firefly, Canva, Kling, Pika, Meta AI |

### Hazır araçlar

| Araç | Tür | Fiyat | Not |
|---|---|---|---|
| Pollinations (Flux) | Görsel | Ücretsiz | Anahtarsız; hızlı deneme için |
| OpenAI GPT Image | Görsel | Ücretli | ChatGPT'nin görsel modeli; oranı prompt'ta belirtin |
| Google Gemini (Nano Banana) | Görsel | Ücretsiz katman | Google AI Studio'dan kotalı ücretsiz anahtar |
| Google Gemini Omni Flash | Video | Ücretli | Sesli video; yalnızca 16:9 ve 9:16 |
| xAI Grok Imagine | Görsel / Video | Ücretli | Sesli kısa video |
| Stability AI, Black Forest Labs FLUX, Ideogram, Luma Photon | Görsel | Ücretli | Ideogram görsel içinde yazıda güçlüdür |
| Together AI, Hugging Face | Görsel | Ücretsiz katman | Deneme kredisi / aylık kota |
| Runway Gen-4.5, Luma Dream Machine, MiniMax Hailuo | Video | Ücretli | Sinematik video üretimi |
| Replicate, fal.ai | Görsel / Video | Ücretli | Kling, Wan, Seedance, Recraft vb. binlerce model |
| Stable Diffusion WebUI (A1111/Forge) | Görsel | Yerel | Kendi GPU'nuzda, internetsiz ve ücretsiz |
| ChatGPT, Gemini, Copilot, Meta AI, Midjourney, Leonardo, Firefly, Canva, Krea, Freepik, Runway, Luma, Kling, Hailuo, Pika, PixVerse, Vidu, Higgsfield, Grok, Google Flow, ComfyUI | Web | Değişir | Site üzerinden üretilip içe aktarılır |

> **Not:** Claude doğrudan fotoğraf veya video üretmez; SVG, diyagram, grafik ve HTML tabanlı görseller hazırlar. Listede bu notla web aracı olarak yer alır; indirdiğiniz PNG/SVG dosyasını içe aktarabilirsiniz.

### API anahtarı girme

1. Listeden anahtar isteyen bir aracı seçin.
2. **3. Üret** bölümündeki **Anahtar al** bağlantısıyla aracın anahtar sayfasını açın ve anahtar oluşturun.
3. Anahtarı **API anahtarı** alanına yapıştırın; göz düğmesiyle gösterip gizleyebilirsiniz. Anahtar geçerliyse yanında **hazır** yazar.
4. Anahtarı kalıcı saklamak istiyorsanız **Anahtarları hatırla** kutusunu işaretleyin.
5. Aynı firmanın görsel ve video araçları tek anahtarı paylaşır (ör. Gemini görsel ve video, Grok görsel ve video).
6. Alan boşsa anahtar ortam değişkeninden okunur (ör. `OPENAI_API_KEY`, `GEMINI_API_KEY`, `XAI_API_KEY`).
7. **Model** alanından aracın modelini seçin veya yeni çıkan bir modelin adını elle yazın.

> **Önemli:** **Anahtarları hatırla** kapalıyken anahtarlar diske yazılmaz, uygulama kapanınca silinir. Açıksa ayar dosyasında (`~/.ekran_kayit_pro.json`) düz metin olarak saklanır; ortak kullanılan bilgisayarlarda bu seçeneği açmayın. Ücretli API'ler her üretimde hesabınızdan ücret düşer.

### Web sitesindeki araçlarla üretme

1. Listenin **Web sitesinde** grubundan bir araç seçin (ör. Midjourney, Kling).
2. **Prompt'u kopyala ve siteyi aç** düğmesine basın; site tarayıcıda açılır, prompt panoya kopyalanır.
3. Sitede prompt alanına Ctrl+V ile yapıştırıp üretin ve sonucu indirin.
4. Uygulamadaki **İndirilenler izleniyor** kartında dosya belirir; **Sonuçlara al** ile listeye ekleyin.
5. İşiniz bitince **İzlemeyi durdur**'a basın.

### Sonuçları içe aktarma

| Düğme | İşlev |
|---|---|
| Timeline'a ekle | Video timeline'ın sonuna eklenir; görsel için şekil/görsel penceresi oynatma kafası konumunda açılır. |
| Üst katman | (Video) Oynatma kafasının olduğu yere ilk boş üst katmana (V2–V4) ekler. |
| Görselden Video | (Görsel) Düzenleme › Görselden Video listesine varsayılan süreyle ekler. |
| Kütüphane | Timeline › Kütüphane sekmesine ekler; daha sonra kullanmak için. |
| Aç / Klasörde göster | Dosyayı varsayılan programda açar veya Gezgin'de seçili gösterir. |
| Listeden kaldır | Yalnızca listeden çıkarır; dosya diskte kalır. |

**Hazır dosyayı içe aktar › Dosya seç…** ile başka bir yerde ürettiğiniz görsel/videoları da listeye alabilirsiniz. **AI klasörünü aç** tüm üretimlerin kaydedildiği klasörü açar.

### Yeni araç ekleme ve düzenleme

Listede olmayan bir aracı eklemek veya bir aracın adresi/modeli değiştiğinde güncellemek için **Yeni araç ekle** ya da **Seçiliyi düzenle**'yi kullanın. Açılan şablon penceresinde:

| Alan | Açıklama |
|---|---|
| Ad, Firma, Tür, Fiyat, Not | Listede görünen bilgiler. Tür: Görsel, Video veya ikisi. |
| Çalışma | API (uygulama içinden) veya Web sitesi. Web için yalnızca adres yeterlidir. |
| Anahtar grubu / Ortam değişkeni | Aynı anahtarı paylaşacak araçlar için ortak ad; anahtar boşsa okunacak değişken. |
| Yöntem, Adres, Başlıklar | İstek türü (POST/GET), URL ve her satıra bir "Ad: değer" başlığı (ör. `Authorization: Bearer {key}`). |
| Gövde türü / Gövde | JSON, Form (multipart, her satır `alan=değer`) veya Yok. |
| Sonuç yolu | Yanıtta görselin/videonun yeri (ör. `data.0.url`). Boş bırakılırsa otomatik bulunur. |
| İş kimliği / Yoklama | Uzun süren video işlerinde iş kimliğinin yolu, durum adresi, durum alanı ve "tamamlandı / hata" değerleri. |
| Sonuç adresi | İş bitince sonucun ayrıca alınacağı adres (bazı servisler için). |
| Zaman aşımı | Üretimin en fazla bekleneceği süre (dakika). |

| Değişken | Yerine konan değer |
|---|---|
| `{prompt}` / `{negative}` | Prompt ve negatif prompt (JSON'da kaçışlı, adreste URL kodlu) |
| `{model}` / `{key}` | Seçili model / API anahtarı |
| `{width}` `{height}` `{size}` | Genişlik, yükseklik, 1024x1024 biçimi |
| `{aspect}` `{aspect_x}` `{wxh_colon}` `{orient}` | 16:9 · 16x9 · 1280:720 · 16:9 veya 9:16 |
| `{duration}` `{seed}` | Video süresi (sn) ve tohum |
| `{id}` `{poll}` `{$yol}` | İş kimliği, yoklama adresi ve son JSON yanıtından herhangi bir değer |

- **Kopyasını oluştur:** hazır bir aracı temel alıp yeni araç yapar.
- **Varsayılana döndür:** düzenlediğiniz hazır aracı ilk hâline getirir; eklediğiniz araçlarda bu düğme **Sil** olur.
- **JSON olarak paylaş / yükle:** şablonu panoya kopyalar veya yapıştırılan JSON'dan yükler.
- Ana ekrandaki **Dışa aktar / İçe aktar** düğmeleri tüm özel ve düzenlenmiş araçları tek JSON dosyasında yedekler veya başka bilgisayara taşır.

### Yerel üretim (internetsiz)

Stable Diffusion WebUI (AUTOMATIC1111 veya Forge) kuruluysa `--api` parametresiyle başlatın; **Stable Diffusion WebUI** aracı `127.0.0.1:7860` adresine bağlanır. Ücret ve internet gerekmez, ancak güçlü bir ekran kartı gerekir. ComfyUI kullanıyorsanız web aracı olarak açıp çıktı klasöründen içe aktarın.

### Sık karşılaşılan hatalar

| Mesaj / Belirti | Çözüm |
|---|---|
| HTTP 401 / 403 | API anahtarı hatalı veya yetkisiz; anahtarı yeniden kopyalayın, hesabın API erişimini kontrol edin. |
| HTTP 402 | Hesapta kredi/bakiye yok; servis panelinden bakiye yükleyin. |
| HTTP 404 | Model adı veya adres değişmiş; Model alanını güncelleyin ya da şablonu düzenleyin. |
| HTTP 429 | İstek sınırına ulaşıldı; birkaç dakika bekleyin veya ücretli katmana geçin. |
| curl.exe bulunamadı | Windows 10 (1803) ve sonrasında yerleşiktir; eski sistemlerde curl kurulup PATH'e eklenmelidir. |
| Bağlantı hatası / zaman aşımı | İnternet bağlantısını, proxy/güvenlik duvarını ve yerel sunucunun açık olduğunu kontrol edin; şablonda zaman aşımını artırın. |
| Yanıtta görsel/video bulunamadı | Servisin yanıt biçimi değişmiş olabilir; şablondaki Sonuç yolu'nu güncelleyin. |
| İndirilen dosya algılanmıyor | Tarayıcının indirme klasörünün **İndirilenler** olduğundan emin olun veya **Dosya seç…** ile elle ekleyin. |

> **Dikkat:** Üretilen içeriklerin kullanım hakları servisten servise değişir. Ticari projelerde aracın lisans koşullarını kontrol edin; gerçek kişilerin veya markaların izinsiz görüntüsünü üretmeyin.

---

## 25. Ayarlar ve Yapılandırma

| Grup | İçerik |
|---|---|
| İmleç Vurgusu | Aç/kapat, renk ve boyut. |
| Filigran | Etkinlik, metin, görsel, konum ve saydamlık. |
| Canlı Zoom | Yakınlaştırma oranı ve sıfırlama. |
| Otomatik imleç takipli zoom | Yakınlaşma seviyesi, bekleme süresi, yalnızca tıklayınca. |
| Zamanlı Kayıt | Zamanlayıcı, başlangıç ve bitiş saati. |
| Canlı Yayın | Platform, sunucu, anahtar, çözünürlük, bitrate. |
| Kısayol Tuşları | Kayıt ve çizim eylemleri için tuş atamaları. |
| Ayarları Kaydet | Tercihleri ayar dosyasına yazar. |

> **Dikkat:** Ayar dosyasını (`~/.ekran_kayit_pro.json`) elle düzenlemeniz gerekiyorsa önce uygulamayı kapatın ve yedek alın. JSON'daki virgül veya tırnak hatası ayarların okunamamasına yol açar. Ayarları sıfırlamak için dosyayı silip uygulamayı yeniden başlatın.

---

## 26. Klavye Kısayolları Özeti

### Global (her yerde)

| Tuş | Eylem |
|---|---|
| F9 | Kayıt başlat |
| F10 | Duraklat / devam |
| F11 | Durdur |
| F12 | Ekran görüntüsü |
| (atanabilir) | Çizim modu aç/kapat |

### Timeline

| Tuş | Eylem |
|---|---|
| Ctrl+S | Projeyi kaydet |
| Ctrl+Shift+S | Farklı kaydet |
| Ctrl+O | Proje aç |
| Ctrl+Z | Geri al |
| Ctrl+Y / Ctrl+Shift+Z | Yinele |
| Delete | Seçili öğeyi sil |

### PDF Anlatım

| Tuş | Eylem |
|---|---|
| ← → PgUp PgDn Boşluk | Sayfa değiştir |
| Home / End | İlk / son sayfa |
| Ctrl+tekerlek, + / − | Yakınlaştır / uzaklaştır |
| Ctrl+0 | Genişliğe sığdır |
| V P H I A R O T E L S | Kaydır, Kalem, Vurgulayıcı, Çizgi, Ok, Dikdörtgen, Elips, Metin, Silgi, Lazer, Spot |
| Ctrl+Z / Ctrl+Y | Geri al / yinele |
| Del | Sayfadaki çizimleri temizle |
| Esc | Odak modundan çık |

---

## 27. Önerilen İş Akışları

### Öğretici ekran kaydı

1. Kayıt alanını tam ekran veya pencere olarak seçin.
2. FPS'i 30, kaliteyi **Yüksek (CRF 18)** yapın.
3. Mikrofonu, gerekiyorsa sistem sesini etkinleştirin.
4. Webcam kullanacaksanız PiP'yi açıp köşeye yerleştirin.
5. İmleç vurgusunu, otomatik zoom'u ve filigranı ayarlayın.
6. 20 saniyelik test kaydı alın.
7. Asıl kaydı alın, **Timeline'da aç** ile kurguya geçin; kırpın ve altyazı ekleyin.

### PDF ile ders anlatımı

1. PDF Anlatım modülünde dosyayı açın.
2. Kayıt modülünde PDF penceresini (Pencere / Web Sayfası Seç) veya ekran alanını seçin.
3. Mikrofonu etkinleştirin.
4. Araçları deneme sayfasında test edin; gerekirse odak modunu açın.
5. Kaydı alın ve sayfa geçişlerini kontrol edin.

### Canlı ders yayını

1. **Ayarlar › Canlı Yayın**'da platform ve yayın anahtarını girin.
2. 720p / 4500 kbps ile başlayın.
3. "Kayıt başlayınca canlı yayın da başlasın" kutusunu işaretleyin.
4. F9 ile yayın + kaydı başlatın; atlanan kare sayısını izleyin.

### Çok klipli video hazırlama

1. Yeni timeline projesi oluşturun; medyayı Kütüphane'ye aktarın.
2. Ağır videolar için proxy üretin.
3. Klipleri sıraya koyun, gereksiz kısımları bölüp silin (Mıknatıs/Ripple).
4. Üst katman, metin, altyazı, geçiş ve renk düzenlemesi ekleyin.
5. Projeyi `.aptproj` olarak kaydedin.
6. Önizleyip dışa aktarın.

### Yapay zeka ile tanıtım videosu

1. Yapay Zeka modülünde 16:9 boyutu seçip sahne görsellerini üretin.
2. Gerekirse bir video aracıyla 5–10 saniyelik hareketli sahneler üretin.
3. Görselleri Görselden Video listesine, videoları Timeline'a aktarın.
4. Timeline'da metin, müzik ve geçişleri ekleyin.
5. Önizleyip dışa aktarın.

### Podcast / ses temizleme

1. Ses Editörü'nde kaydı açın.
2. Baş ve son sessizlikleri kırpın.
3. Gürültü temizleme ve normalizasyonu hafif düzeyde uygulayın.
4. Önizleyin; bozulma varsa ayarı azaltın.
5. Orijinali koruyarak yeni dosyaya kaydedin.

---

## 28. Sorun Giderme

### Uygulama açılmıyor

- Doğru işletim sistemi paketini kullandığınızı doğrulayın.
- Güvenlik yazılımının dosyayı karantinaya almadığını kontrol edin.
- Uygulamayı farklı bir klasöre çıkarıp yeniden deneyin.

### FFmpeg bulunamadı

- FFmpeg'in kurulu olduğundan emin olun ve `ffmpeg -version` çalıştırın.
- Komut bulunamıyorsa FFmpeg `bin` klasörünü PATH'e ekleyip uygulamayı yeniden başlatın.

### Kayıt başlamıyor / boş dosya

- **Ekran Kaydı › Etkin** seçeneğini kontrol edin.
- Seçilen pencere/bölgenin hâlâ mevcut olduğundan emin olun.
- Çıktı klasörünün yazılabilir olduğunu ve disk alanını kontrol edin.
- Daha düşük FPS ve küçük alanla test edin.

### Video takılıyor / FPS düşük

- 60 yerine 30 veya 24 FPS deneyin; kayıt alanını küçültün.
- Ağır uygulamaları kapatın; webcam ve otomatik zoom'u test için kapatın.
- Kaliteyi **Orta (CRF 23)** yapıp işlemci yükünü karşılaştırın.

### Ses yok

- **Ses › Etkin** seçeneğini ve doğru giriş/çıkış aygıtını kontrol edin.
- Windows mikrofon/gizlilik izinlerini kontrol edin.
- Önce yalnızca mikrofon, sonra yalnızca sistem sesiyle test edin.

### Ses görüntüden önce/sonra

- Aynı örnekleme hızında yeni test kaydı alın; kayıtta aygıt değiştirmeyin.
- Kayma artıyorsa FPS'i 30'a düşürüp sistem yükünü azaltın.
- Yalnızca birleştirilmiş dosyadaysa kaynakların FPS, örnekleme hızı ve codec'ini karşılaştırın.

### Webcam görünmüyor

- Kamera indeksini değiştirin; başka uygulamanın kamerayı kullanmadığını kontrol edin.
- Desteklenen çözünürlükleri yeniden sorgulayın; kamera izinlerini kontrol edin.

### Pencere kaydı siyah

- ScreenCraft otomatik olarak ekrandan kırpmaya geçer; pencerenin üstte ve görünür olduğundan emin olun.
- Pencere simge durumundaysa geri yükleyin.

### Çizimde siyah arka plan

- Çizim modunu kapatıp kaydın normal olduğunu doğrulayın.
- Çizim katmanını temizleyip yeniden deneyin; kısa bir tam ekran testi yapın.

### Video birleştirme başarısız

- Tüm kaynakların açılabildiğini kontrol edin.
- Olağandışı karakterli yolları kısa, sade bir klasöre kopyalayın.
- Önce iki dosyayla test edin; hata mesajının tamamını saklayın.

### Canlı yayın bağlanmıyor

- Sunucu adresini ve yayın anahtarını kontrol edin.
- Atlanan kare artıyorsa bitrate/çözünürlüğü düşürün; ağ bağlantınızı kontrol edin.

### Timeline'da medya bulunamadı

- Proje dosyasının medyayı gömmediğini unutmayın; dosyaları eski konumuna geri koyun.
- Harici diskin bağlı olduğundan emin olun.

### Önizleme yavaş

- Proxy üretip **Önizlemede proxy kullan** seçeneğini açın.
- Önizleme boyutunu küçültün.

### PDF açılmıyor

- PDF'in başka okuyucuda açıldığını, bozuk veya parolalı olmadığını doğrulayın.
- `pdfium.dll`'nin `ScreenCraft.exe` ile aynı klasörde olduğundan emin olun.

---

## 29. Kontrol Listeleri

### Kayıt öncesi

- [ ] Doğru ekran, pencere veya bölge seçildi.
- [ ] FPS ve kalite hedefe uygun.
- [ ] Çıktı klasörü doğru ve yeterli boş alan var.
- [ ] Mikrofon / sistem sesi kaynağı doğru.
- [ ] Webcam ve PiP konumu kontrol edildi.
- [ ] Filigran, imleç vurgusu ve zoom ayarları kontrol edildi.
- [ ] Canlı yayın yapılacaksa anahtar ve bitrate kontrol edildi.
- [ ] Kısa test kaydı oynatıldı.

### Kayıt sonrası

- [ ] Dosya oluştu ve boyutu sıfır değil.
- [ ] Görüntü baştan sona oynuyor.
- [ ] Ses duyuluyor ve görüntüyle eşzamanlı.
- [ ] Hareket akıcılığı kabul edilebilir.
- [ ] Çizim, webcam ve filigran katmanları doğru görünüyor.
- [ ] Proje ve kaynak dosyalar yedeklendi.

---

## 30. Terimler Sözlüğü

| Terim | Açıklama |
|---|---|
| FPS | Saniyedeki kare sayısı; hareket akıcılığıyla ilişkilidir |
| CRF | H.264 kalite hedefi; düşük değer daha yüksek kalite / daha büyük dosya |
| PiP | Picture-in-Picture; ana görüntü üzerindeki küçük webcam penceresi |
| WASAPI Loopback | Windows ses çıkışını sistem sesi olarak yakalama yöntemi |
| Örnekleme hızı | Sesin saniyede kaç örnekle sayısallaştırıldığı |
| Senkronizasyon | Ses ve görüntünün zaman bakımından eşleşmesi |
| RTMP | Canlı yayın platformlarına görüntü aktarma protokolü |
| Bitrate | Saniyede aktarılan veri miktarı (kbps) |
| Timeline | Video/ses/katmanların zaman ekseninde düzenlendiği kurgu alanı |
| Playhead | Timeline üzerinde geçerli oynatma/kesme konumu |
| Katman (V2–V4) | Ana videonun üzerine bindirilen ek video hatları |
| Proxy | Önizlemeyi hızlandıran düşük çözünürlüklü kopya |
| LUT | Renk dönüşüm tablosu (.cube, .3dl vb.) |
| Ripple silme | Silinen öğeden sonrakilerin boşluğu kapatacak şekilde kayması |
| Mıknatıs / Snap | Öğelerin kenar ve hizalama noktalarına yapışması |
| SRT / VTT | Altyazı zamanlaması ve metnini taşıyan dosya biçimleri |
| .aptproj | ScreenCraft Timeline proje dosyası |

---

## 31. Hakkında ve Destek

| Bilgi | Değer |
|---|---|
| Uygulama | ScreenCraft — Modern ekran kaydedici, video/ses editörü |
| Sürüm | 1.0.34 |
| Geliştirici / Yayıncı | Emrullah ALKAÇ |
| GitHub | github.com/emralkac21 |
| YouTube | @yazılımhocası-p9c |
| Uygulama içi yardım | Yardım modülü › Temel İşlevler Kılavuzu, Kullanım Kılavuzu videosu, Geliştirici ve Bağlantılar |

> **İpucu:** En iyi sonuç için önce kısa bir deneme kaydı alın. FPS, kalite, ses kaynağı ve webcam ayarlarını aynı anda değil, birer birer değiştirin; böylece olası sorunların kaynağını kolayca bulabilirsiniz.
