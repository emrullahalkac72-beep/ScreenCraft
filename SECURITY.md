# Güvenlik Politikası

## Desteklenen sürümler

| Sürüm | Destek |
|---|---|
| 1.0.x | Aktif olarak destekleniyor |
| 1.0.x öncesi | Desteklenmiyor |

## Güvenlik açığı bildirimi

Lütfen güvenlik açıklarını **herkese açık issue olarak bildirmeyin**.

Tercih edilen yöntem: GitHub deposunun **Security → Advisories → Report a vulnerability** bölümünü kullanın.

Alternatif olarak `emrullahalkac72@gmail.com` adresine şu bilgilerle yazın:

- Etkilenen sürüm ve işletim sistemi
- Açığın türü ve etkisi
- Yeniden üretme adımları veya kavram kanıtı
- Varsa önerilen düzeltme

Bildiriminizi mümkün olan en kısa sürede inceleyip size dönüş yapacağız. Düzeltme yayınlanana kadar ayrıntıları gizli tutmanızı rica ederiz.

## Kapsam notları

- ScreenCraft, FFmpeg, `yt-dlp` ve `curl.exe` gibi harici araçları çalıştırır. Bu araçların kendi güvenlik güncellemelerinden kullanıcı sorumludur.
- API anahtarları ve yayın anahtarları varsayılan olarak diske yazılmaz. "Hatırla" seçeneği açılırsa `%USERPROFILE%\.ekran_kayit_pro.json` içinde **düz metin** olarak saklanır.
- Timeline projeleri medya dosyalarını gömmez; yalnızca yolları saklar. Güvenilmeyen `.aptproj` dosyalarını açarken medya yollarını kontrol edin.
- AI sağlayıcı şablonları kullanıcı tarafından düzenlenebilir. Yalnızca güvendiğiniz adreslere istek gönderin.
