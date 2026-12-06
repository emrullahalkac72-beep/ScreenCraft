//! Yapay zeka ile görsel / video üretimi.
//!
//! Her yapay zeka aracı bir **sağlayıcı şablonu** (`Provider`) ile tanımlanır: istek adresi,
//! başlıklar, gövde şablonu ve yanıttan sonucun nasıl alınacağı. Hazır şablonlar
//! `builtin_providers()` içindedir; kullanıcı bunları düzenleyebilir veya yeni sağlayıcı
//! ekleyebilir. Böylece bir servis API'sini değiştirdiğinde ya da yeni bir araç çıktığında
//! kod değiştirmeden uyum sağlanır.
//!
//! HTTP istekleri Windows 10/11 ile birlikte gelen `curl.exe` üzerinden yapılır; ek bir Rust
//! bağımlılığı gerekmez.
//!
//! Şablon değişkenleri:
//! `{prompt}` `{negative}` `{model}` `{width}` `{height}` `{size}` (1024x1024)
//! `{wxh_colon}` (1280:720) `{aspect}` (16:9) `{aspect_x}` (16x9) `{orient}` (16:9 / 9:16)
//! `{duration}` `{seed}` `{key}` `{id}` (iş kimliği) `{poll}` (yoklama adresi)
//! `{$yol.0.alan}` (son JSON yanıtından değer).
use crate::util;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

// ------------------------------------------------------------------ tipler
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AiKind {
    #[default]
    Image,
    Video,
    /// Web araçları için: hem görsel hem video üretebilir.
    Both,
}

impl AiKind {
    pub fn label(self) -> &'static str {
        match self {
            AiKind::Image => "Görsel",
            AiKind::Video => "Video",
            AiKind::Both => "Görsel + Video",
        }
    }
    pub fn matches(self, want: AiKind) -> bool {
        self == want || self == AiKind::Both || want == AiKind::Both
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AiMode {
    /// Uygulama içinden API ile üretim.
    #[default]
    Api,
    /// Aracın web sitesi açılır, prompt panoya kopyalanır, indirilen dosya içe aktarılır.
    Web,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BodyType {
    #[default]
    Json,
    /// Her satır `alan=değer` (değer `@dosya:` ile başlarsa dosya yüklenir).
    Multipart,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Pricing {
    #[default]
    Paid,
    FreeTier,
    Free,
    Local,
}

impl Pricing {
    pub fn label(self) -> &'static str {
        match self {
            Pricing::Paid => "Ücretli",
            Pricing::FreeTier => "Ücretsiz katman",
            Pricing::Free => "Ücretsiz",
            Pricing::Local => "Yerel (ücretsiz)",
        }
    }
    pub const ALL: [Pricing; 4] = [
        Pricing::Free,
        Pricing::FreeTier,
        Pricing::Paid,
        Pricing::Local,
    ];
}

/// Bir yapay zeka aracının şablonu.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub kind: AiKind,
    pub mode: AiMode,
    pub pricing: Pricing,
    pub note: String,
    /// Web modunda açılacak adres (API modunda bilgi bağlantısı).
    pub web_url: String,
    /// API anahtarının alınacağı sayfa.
    pub key_url: String,
    /// Anahtar paylaşım grubu (aynı firmanın görsel ve video şablonları tek anahtarı kullanır).
    pub key_id: String,
    /// Anahtar boşsa okunacak ortam değişkeni (ör. OPENAI_API_KEY).
    pub env_var: String,
    pub needs_key: bool,
    pub model: String,
    pub models: Vec<String>,
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body_type: BodyType,
    pub body: String,
    /// Sonucun JSON yolu (ör. `data.0.b64_json`). Boşsa otomatik bulunur.
    pub result_path: String,
    /// Eşzamansız işlerde iş kimliğinin yolu (ör. `id`). Boşsa yanıt doğrudan sonuçtur.
    pub job_id_path: String,
    /// Gönderim yanıtında hazır yoklama adresi varsa yolu (ör. `polling_url`, `urls.get`).
    pub poll_url_path: String,
    /// Yoklama adresi şablonu (`{id}`, `{poll}`, `{$yol}` kullanılabilir).
    pub poll_url: String,
    pub status_path: String,
    /// Virgülle ayrılmış "tamamlandı" değerleri (büyük/küçük harf duyarsız).
    pub done_values: String,
    pub fail_values: String,
    /// İş bitince sonucun ayrıca alınacağı adres yolu (gönderim yanıtında, ör. fal `response_url`).
    pub result_url_path: String,
    /// İş bitince sonucun alınacağı adres şablonu (`{id}`, `{$yol}`).
    pub result_url: String,
    /// Sonuç dosyası indirilirken kimlik başlıkları da gönderilsin mi?
    pub download_auth: bool,
    pub timeout_min: u32,
    pub builtin: bool,
}

impl Default for Provider {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            vendor: String::new(),
            kind: AiKind::Image,
            mode: AiMode::Api,
            pricing: Pricing::Paid,
            note: String::new(),
            web_url: String::new(),
            key_url: String::new(),
            key_id: String::new(),
            env_var: String::new(),
            needs_key: true,
            model: String::new(),
            models: Vec::new(),
            method: "POST".into(),
            url: String::new(),
            headers: Vec::new(),
            body_type: BodyType::Json,
            body: String::new(),
            result_path: String::new(),
            job_id_path: String::new(),
            poll_url_path: String::new(),
            poll_url: String::new(),
            status_path: String::new(),
            done_values: "completed,succeeded,success,done,ready,complete,true".into(),
            fail_values: "failed,error,canceled,cancelled,expired,rejected".into(),
            result_url_path: String::new(),
            result_url: String::new(),
            download_auth: false,
            timeout_min: 15,
            builtin: false,
        }
    }
}

impl Provider {
    pub fn key_group(&self) -> String {
        if self.key_id.trim().is_empty() {
            self.id.clone()
        } else {
            self.key_id.clone()
        }
    }
    pub fn is_async(&self) -> bool {
        !self.job_id_path.trim().is_empty() || !self.poll_url_path.trim().is_empty()
    }
}

/// Üretim parametreleri.
#[derive(Clone, Debug, Default)]
pub struct GenParams {
    pub prompt: String,
    pub negative: String,
    pub model: String,
    pub width: u32,
    pub height: u32,
    pub duration: u32,
    pub seed: String,
    pub key: String,
}

/// Yapay zeka modülünün kalıcı ayarları (ayar dosyasında saklanır).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AiSettings {
    pub kind: AiKind,
    pub selected_image: String,
    pub selected_video: String,
    pub width: u32,
    pub height: u32,
    pub duration: u32,
    /// Kullanıcının eklediği sağlayıcılar.
    pub custom: Vec<Provider>,
    /// Düzenlenmiş hazır sağlayıcılar (aynı `id` ile hazır şablonun yerine geçer).
    pub overrides: Vec<Provider>,
    /// Anahtar grubu -> API anahtarı (yalnızca `remember_keys` açıksa diske yazılır).
    pub keys: Vec<(String, String)>,
    pub remember_keys: bool,
    /// Sağlayıcı -> son seçilen model.
    pub models: Vec<(String, String)>,
    /// Son kullanılan promptlar (en yeni başta).
    pub history: Vec<String>,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            kind: AiKind::Image,
            selected_image: "pollinations".into(),
            selected_video: "web_gemini".into(),
            width: 1280,
            height: 720,
            duration: 5,
            custom: Vec::new(),
            overrides: Vec::new(),
            keys: Vec::new(),
            remember_keys: false,
            models: Vec::new(),
            history: Vec::new(),
        }
    }
}

impl AiSettings {
    /// Hazır + düzenlenmiş + kullanıcı sağlayıcılarının tam listesi.
    pub fn providers(&self) -> Vec<Provider> {
        let mut out: Vec<Provider> = builtin_providers()
            .into_iter()
            .map(|b| {
                self.overrides
                    .iter()
                    .find(|o| o.id == b.id)
                    .cloned()
                    .map(|mut o| {
                        o.builtin = true;
                        o
                    })
                    .unwrap_or(b)
            })
            .collect();
        for c in &self.custom {
            if !out.iter().any(|p| p.id == c.id) {
                let mut c = c.clone();
                c.builtin = false;
                out.push(c);
            }
        }
        out
    }

    pub fn key_for(&self, p: &Provider) -> String {
        let g = p.key_group();
        let k = self
            .keys
            .iter()
            .find(|(id, _)| *id == g)
            .map(|(_, k)| k.trim().to_string())
            .unwrap_or_default();
        if !k.is_empty() {
            return k;
        }
        if !p.env_var.trim().is_empty() {
            if let Ok(v) = std::env::var(p.env_var.trim()) {
                return v.trim().to_string();
            }
        }
        String::new()
    }

    pub fn set_key(&mut self, group: &str, key: String) {
        if let Some(e) = self.keys.iter_mut().find(|(id, _)| id == group) {
            e.1 = key;
        } else {
            self.keys.push((group.to_string(), key));
        }
    }

    pub fn model_for(&self, p: &Provider) -> String {
        self.models
            .iter()
            .find(|(id, _)| *id == p.id)
            .map(|(_, m)| m.clone())
            .filter(|m| !m.trim().is_empty())
            .unwrap_or_else(|| p.model.clone())
    }

    pub fn set_model(&mut self, id: &str, model: String) {
        if let Some(e) = self.models.iter_mut().find(|(i, _)| i == id) {
            e.1 = model;
        } else {
            self.models.push((id.to_string(), model));
        }
    }

    /// Bir sağlayıcıyı kaydeder: hazır şablonsa düzenleme olarak, değilse özel sağlayıcı olarak.
    pub fn upsert(&mut self, p: Provider) {
        let is_builtin = builtin_providers().iter().any(|b| b.id == p.id);
        let list = if is_builtin {
            &mut self.overrides
        } else {
            &mut self.custom
        };
        if let Some(e) = list.iter_mut().find(|x| x.id == p.id) {
            *e = p;
        } else {
            list.push(p);
        }
    }

    pub fn remove(&mut self, id: &str) {
        self.custom.retain(|p| p.id != id);
        self.overrides.retain(|p| p.id != id);
    }

    pub fn push_history(&mut self, prompt: &str) {
        let p = prompt.trim();
        if p.is_empty() {
            return;
        }
        self.history.retain(|h| h != p);
        self.history.insert(0, p.to_string());
        self.history.truncate(25);
    }
}

// ------------------------------------------------------------------ hazır sağlayıcılar
fn h(k: &str, v: &str) -> (String, String) {
    (k.to_string(), v.to_string())
}

fn web(
    id: &str,
    name: &str,
    vendor: &str,
    kind: AiKind,
    pricing: Pricing,
    url: &str,
    note: &str,
) -> Provider {
    Provider {
        id: id.into(),
        name: name.into(),
        vendor: vendor.into(),
        kind,
        mode: AiMode::Web,
        pricing,
        web_url: url.into(),
        note: note.into(),
        needs_key: false,
        method: String::new(),
        builtin: true,
        ..Default::default()
    }
}

/// Uygulamayla gelen hazır sağlayıcı şablonları.
pub fn builtin_providers() -> Vec<Provider> {
    let mut v: Vec<Provider> = Vec::new();

    // ======================= GÖRSEL — API
    v.push(Provider {
        id: "pollinations".into(),
        name: "Pollinations (Flux)".into(),
        vendor: "Pollinations.ai".into(),
        kind: AiKind::Image,
        pricing: Pricing::Free,
        note: "Anahtar gerektirmez. Hızlı deneme için idealdir; yoğunlukta yavaşlayabilir.".into(),
        web_url: "https://pollinations.ai".into(),
        needs_key: false,
        model: "flux".into(),
        models: vec!["flux".into(), "turbo".into(), "kontext".into()],
        method: "GET".into(),
        url: "https://image.pollinations.ai/prompt/{prompt}?width={width}&height={height}&model={model}&seed={seed}&nologo=true".into(),
        body_type: BodyType::None,
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "openai_image".into(),
        name: "OpenAI GPT Image".into(),
        vendor: "OpenAI (ChatGPT)".into(),
        kind: AiKind::Image,
        pricing: Pricing::Paid,
        note:
            "ChatGPT'nin görsel modeli. Boyut 'auto' gönderilir; en-boy oranını prompt'ta belirtin."
                .into(),
        web_url: "https://platform.openai.com".into(),
        key_url: "https://platform.openai.com/api-keys".into(),
        key_id: "openai".into(),
        env_var: "OPENAI_API_KEY".into(),
        model: "gpt-image-2".into(),
        models: vec![
            "gpt-image-2".into(),
            "gpt-image-2.5-flare".into(),
            "gpt-image-2.5-sunburst".into(),
            "gpt-image-1.5".into(),
            "gpt-image-1-mini".into(),
        ],
        url: "https://api.openai.com/v1/images/generations".into(),
        headers: vec![
            h("Authorization", "Bearer {key}"),
            h("Content-Type", "application/json"),
        ],
        body: r#"{"model":"{model}","prompt":"{prompt}","size":"auto","n":1}"#.into(),
        result_path: "data.0.b64_json".into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "gemini_image".into(),
        name: "Google Gemini (Nano Banana)".into(),
        vendor: "Google Gemini".into(),
        kind: AiKind::Image,
        pricing: Pricing::FreeTier,
        note: "Gemini'nin yerleşik görsel üretimi. Google AI Studio'dan ücretsiz anahtar alınabilir (kotalı).".into(),
        web_url: "https://aistudio.google.com".into(),
        key_url: "https://aistudio.google.com/apikey".into(),
        key_id: "google".into(),
        env_var: "GEMINI_API_KEY".into(),
        model: "gemini-3.1-flash-image".into(),
        models: vec!["gemini-3.1-flash-image".into(), "gemini-3-pro-image".into(), "gemini-2.5-flash-image".into()],
        url: "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent".into(),
        headers: vec![h("x-goog-api-key", "{key}"), h("Content-Type", "application/json")],
        body: r#"{"contents":[{"parts":[{"text":"{prompt}. Aspect ratio {aspect}."}]}],"generationConfig":{"responseModalities":["TEXT","IMAGE"]}}"#.into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "xai_image".into(),
        name: "xAI Grok Imagine (Görsel)".into(),
        vendor: "xAI (Grok)".into(),
        kind: AiKind::Image,
        pricing: Pricing::Paid,
        web_url: "https://console.x.ai".into(),
        key_url: "https://console.x.ai".into(),
        key_id: "xai".into(),
        env_var: "XAI_API_KEY".into(),
        model: "grok-imagine-image-2.0".into(),
        models: vec!["grok-imagine-image-2.0".into(), "grok-imagine-image".into()],
        url: "https://api.x.ai/v1/images/generations".into(),
        headers: vec![
            h("Authorization", "Bearer {key}"),
            h("Content-Type", "application/json"),
        ],
        body: r#"{"model":"{model}","prompt":"{prompt}","n":1}"#.into(),
        result_path: "data.0.url".into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "stability".into(),
        name: "Stability AI (Stable Image)".into(),
        vendor: "Stability AI".into(),
        kind: AiKind::Image,
        pricing: Pricing::Paid,
        note: "Model alanı adresteki uç noktadır: core, ultra veya sd3.".into(),
        web_url: "https://platform.stability.ai".into(),
        key_url: "https://platform.stability.ai/account/keys".into(),
        key_id: "stability".into(),
        env_var: "STABILITY_API_KEY".into(),
        model: "core".into(),
        models: vec!["core".into(), "ultra".into(), "sd3".into()],
        url: "https://api.stability.ai/v2beta/stable-image/generate/{model}".into(),
        headers: vec![h("Authorization", "Bearer {key}"), h("Accept", "image/*")],
        body_type: BodyType::Multipart,
        body:
            "prompt={prompt}\nnegative_prompt={negative}\naspect_ratio={aspect}\noutput_format=png"
                .into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "bfl_flux".into(),
        name: "Black Forest Labs FLUX".into(),
        vendor: "Black Forest Labs".into(),
        kind: AiKind::Image,
        pricing: Pricing::Paid,
        note: "FLUX modellerinin resmi API'si. Model alanı uç nokta adıdır.".into(),
        web_url: "https://bfl.ai".into(),
        key_url: "https://api.bfl.ai".into(),
        key_id: "bfl".into(),
        env_var: "BFL_API_KEY".into(),
        model: "flux-pro-1.1".into(),
        models: vec![
            "flux-pro-1.1".into(),
            "flux-pro-1.1-ultra".into(),
            "flux-kontext-pro".into(),
            "flux-dev".into(),
        ],
        url: "https://api.bfl.ai/v1/{model}".into(),
        headers: vec![h("x-key", "{key}"), h("Content-Type", "application/json")],
        body: r#"{"prompt":"{prompt}","width":{width},"height":{height}}"#.into(),
        poll_url_path: "polling_url".into(),
        poll_url: "{poll}".into(),
        status_path: "status".into(),
        done_values: "ready".into(),
        fail_values: "error,failed,content moderated,request moderated".into(),
        result_path: "result.sample".into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "replicate_image".into(),
        name: "Replicate (Görsel modelleri)".into(),
        vendor: "Replicate".into(),
        kind: AiKind::Image,
        pricing: Pricing::Paid,
        note: "Binlerce açık modeli çalıştırır. Model: sahip/model (ör. black-forest-labs/flux-schnell, ideogram-ai/ideogram-v3-turbo).".into(),
        web_url: "https://replicate.com/explore".into(),
        key_url: "https://replicate.com/account/api-tokens".into(),
        key_id: "replicate".into(),
        env_var: "REPLICATE_API_TOKEN".into(),
        model: "black-forest-labs/flux-schnell".into(),
        models: vec![
            "black-forest-labs/flux-schnell".into(),
            "black-forest-labs/flux-1.1-pro".into(),
            "ideogram-ai/ideogram-v3-turbo".into(),
            "recraft-ai/recraft-v3".into(),
            "google/imagen-4".into(),
        ],
        url: "https://api.replicate.com/v1/models/{model}/predictions".into(),
        headers: vec![h("Authorization", "Bearer {key}"), h("Content-Type", "application/json"), h("Prefer", "wait")],
        body: r#"{"input":{"prompt":"{prompt}","aspect_ratio":"{aspect}"}}"#.into(),
        poll_url_path: "urls.get".into(),
        poll_url: "{poll}".into(),
        status_path: "status".into(),
        done_values: "succeeded".into(),
        fail_values: "failed,canceled".into(),
        result_path: "output".into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "fal_image".into(),
        name: "fal.ai (Görsel modelleri)".into(),
        vendor: "fal.ai".into(),
        kind: AiKind::Image,
        pricing: Pricing::Paid,
        note:
            "Çok sayıda model (Flux, Recraft, Ideogram, Seedream…). Model: fal-ai/... uç noktası."
                .into(),
        web_url: "https://fal.ai/models".into(),
        key_url: "https://fal.ai/dashboard/keys".into(),
        key_id: "fal".into(),
        env_var: "FAL_KEY".into(),
        model: "fal-ai/flux/schnell".into(),
        models: vec![
            "fal-ai/flux/schnell".into(),
            "fal-ai/flux-pro/v1.1".into(),
            "fal-ai/recraft-v3".into(),
            "fal-ai/ideogram/v3".into(),
        ],
        url: "https://queue.fal.run/{model}".into(),
        headers: vec![
            h("Authorization", "Key {key}"),
            h("Content-Type", "application/json"),
        ],
        body: r#"{"prompt":"{prompt}","image_size":{"width":{width},"height":{height}}}"#.into(),
        poll_url_path: "status_url".into(),
        poll_url: "{poll}".into(),
        status_path: "status".into(),
        done_values: "completed".into(),
        fail_values: "failed,error".into(),
        result_url_path: "response_url".into(),
        download_auth: false,
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "together_image".into(),
        name: "Together AI (FLUX)".into(),
        vendor: "Together AI".into(),
        kind: AiKind::Image,
        pricing: Pricing::FreeTier,
        note: "Ücretsiz deneme kredisi verilir. Model adını Together model listesinden değiştirebilirsiniz.".into(),
        web_url: "https://www.together.ai".into(),
        key_url: "https://api.together.ai/settings/api-keys".into(),
        key_id: "together".into(),
        env_var: "TOGETHER_API_KEY".into(),
        model: "black-forest-labs/FLUX.1-schnell".into(),
        models: vec!["black-forest-labs/FLUX.1-schnell".into(), "black-forest-labs/FLUX.1.1-pro".into()],
        url: "https://api.together.xyz/v1/images/generations".into(),
        headers: vec![h("Authorization", "Bearer {key}"), h("Content-Type", "application/json")],
        body: r#"{"model":"{model}","prompt":"{prompt}","width":{width},"height":{height},"steps":4,"n":1}"#.into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "hf_image".into(),
        name: "Hugging Face Inference".into(),
        vendor: "Hugging Face".into(),
        kind: AiKind::Image,
        pricing: Pricing::FreeTier,
        note: "Ücretsiz hesapla aylık kotalı kullanım. Model: Hugging Face model kimliği.".into(),
        web_url: "https://huggingface.co/models?pipeline_tag=text-to-image".into(),
        key_url: "https://huggingface.co/settings/tokens".into(),
        key_id: "hf".into(),
        env_var: "HF_TOKEN".into(),
        model: "black-forest-labs/FLUX.1-schnell".into(),
        models: vec![
            "black-forest-labs/FLUX.1-schnell".into(),
            "stabilityai/stable-diffusion-xl-base-1.0".into(),
        ],
        url: "https://router.huggingface.co/hf-inference/models/{model}".into(),
        headers: vec![
            h("Authorization", "Bearer {key}"),
            h("Content-Type", "application/json"),
            h("Accept", "image/png"),
        ],
        body: r#"{"inputs":"{prompt}","parameters":{"width":{width},"height":{height}}}"#.into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "ideogram".into(),
        name: "Ideogram (yazılı görseller)".into(),
        vendor: "Ideogram".into(),
        kind: AiKind::Image,
        pricing: Pricing::Paid,
        note: "Görsel içinde okunaklı yazı/logo üretiminde güçlüdür.".into(),
        web_url: "https://ideogram.ai".into(),
        key_url: "https://ideogram.ai/manage-api".into(),
        key_id: "ideogram".into(),
        env_var: "IDEOGRAM_API_KEY".into(),
        model: "ideogram-v3".into(),
        url: "https://api.ideogram.ai/v1/ideogram-v3/generate".into(),
        headers: vec![h("Api-Key", "{key}")],
        body_type: BodyType::Multipart,
        body: "prompt={prompt}\naspect_ratio={aspect_x}".into(),
        result_path: "data.0.url".into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "luma_image".into(),
        name: "Luma Photon (Görsel)".into(),
        vendor: "Luma AI".into(),
        kind: AiKind::Image,
        pricing: Pricing::Paid,
        web_url: "https://lumalabs.ai".into(),
        key_url: "https://lumalabs.ai/dream-machine/api/keys".into(),
        key_id: "luma".into(),
        env_var: "LUMAAI_API_KEY".into(),
        model: "photon-1".into(),
        models: vec!["photon-1".into(), "photon-flash-1".into()],
        url: "https://api.lumalabs.ai/dream-machine/v1/generations/image".into(),
        headers: vec![
            h("Authorization", "Bearer {key}"),
            h("Content-Type", "application/json"),
        ],
        body: r#"{"prompt":"{prompt}","model":"{model}","aspect_ratio":"{aspect}"}"#.into(),
        job_id_path: "id".into(),
        poll_url: "https://api.lumalabs.ai/dream-machine/v1/generations/{id}".into(),
        status_path: "state".into(),
        done_values: "completed".into(),
        fail_values: "failed".into(),
        result_path: "assets.image".into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "local_sd".into(),
        name: "Stable Diffusion WebUI (A1111 / Forge)".into(),
        vendor: "Kendi bilgisayarınız".into(),
        kind: AiKind::Image,
        pricing: Pricing::Local,
        note: "WebUI'yi --api parametresiyle başlatın. İnternet ve ücret gerekmez; GPU gerekir.".into(),
        web_url: "http://127.0.0.1:7860".into(),
        needs_key: false,
        model: "".into(),
        url: "http://127.0.0.1:7860/sdapi/v1/txt2img".into(),
        headers: vec![h("Content-Type", "application/json")],
        body: r#"{"prompt":"{prompt}","negative_prompt":"{negative}","width":{width},"height":{height},"steps":25}"#.into(),
        result_path: "images.0".into(),
        timeout_min: 30,
        builtin: true,
        ..Default::default()
    });

    // ======================= VİDEO — API
    v.push(Provider {
        id: "gemini_omni_video".into(),
        name: "Google Gemini Omni Flash (Video)".into(),
        vendor: "Google Gemini".into(),
        kind: AiKind::Video,
        pricing: Pricing::Paid,
        note: "Sesli video üretir. Yalnızca 16:9 ve 9:16 desteklenir (genişlik ≥ yükseklik ise 16:9). Üretim birkaç dakika sürebilir.".into(),
        web_url: "https://aistudio.google.com".into(),
        key_url: "https://aistudio.google.com/apikey".into(),
        key_id: "google".into(),
        env_var: "GEMINI_API_KEY".into(),
        model: "gemini-omni-1.1-flash".into(),
        models: vec!["gemini-omni-1.1-flash".into()],
        url: "https://generativelanguage.googleapis.com/v1beta/interactions".into(),
        headers: vec![h("x-goog-api-key", "{key}"), h("Content-Type", "application/json")],
        body: r#"{"model":"{model}","input":"{prompt}","response_format":{"type":"video","aspect_ratio":"{orient}"}}"#.into(),
        timeout_min: 20,
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "xai_video".into(),
        name: "xAI Grok Imagine (Video)".into(),
        vendor: "xAI (Grok)".into(),
        kind: AiKind::Video,
        pricing: Pricing::Paid,
        note: "Sesli kısa video üretir.".into(),
        web_url: "https://console.x.ai".into(),
        key_url: "https://console.x.ai".into(),
        key_id: "xai".into(),
        env_var: "XAI_API_KEY".into(),
        model: "grok-imagine-video-1.5".into(),
        models: vec!["grok-imagine-video-1.5".into(), "grok-imagine-video".into()],
        url: "https://api.x.ai/v1/videos/generations".into(),
        headers: vec![h("Authorization", "Bearer {key}"), h("Content-Type", "application/json")],
        body: r#"{"model":"{model}","prompt":"{prompt}","duration":{duration},"aspect_ratio":"{aspect}"}"#.into(),
        job_id_path: "request_id".into(),
        poll_url: "https://api.x.ai/v1/videos/{id}".into(),
        status_path: "status".into(),
        done_values: "done".into(),
        fail_values: "failed,expired".into(),
        result_path: "video.url".into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "runway_video".into(),
        name: "Runway Gen-4.5 (Video)".into(),
        vendor: "Runway".into(),
        kind: AiKind::Video,
        pricing: Pricing::Paid,
        note: "Oran {genişlik}:{yükseklik} olarak gönderilir (ör. 1280:720 veya 720:1280).".into(),
        web_url: "https://app.runwayml.com".into(),
        key_url: "https://dev.runwayml.com".into(),
        key_id: "runway".into(),
        env_var: "RUNWAYML_API_SECRET".into(),
        model: "gen4.5".into(),
        models: vec!["gen4.5".into(), "veo3.1".into()],
        url: "https://api.dev.runwayml.com/v1/text_to_video".into(),
        headers: vec![
            h("Authorization", "Bearer {key}"),
            h("X-Runway-Version", "2024-11-06"),
            h("Content-Type", "application/json"),
        ],
        body: r#"{"model":"{model}","promptText":"{prompt}","ratio":"{wxh_colon}","duration":{duration}}"#.into(),
        job_id_path: "id".into(),
        poll_url: "https://api.dev.runwayml.com/v1/tasks/{id}".into(),
        status_path: "status".into(),
        done_values: "succeeded".into(),
        fail_values: "failed,cancelled,canceled".into(),
        result_path: "output.0".into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "luma_video".into(),
        name: "Luma Dream Machine (Video)".into(),
        vendor: "Luma AI".into(),
        kind: AiKind::Video,
        pricing: Pricing::Paid,
        web_url: "https://lumalabs.ai/dream-machine".into(),
        key_url: "https://lumalabs.ai/dream-machine/api/keys".into(),
        key_id: "luma".into(),
        env_var: "LUMAAI_API_KEY".into(),
        model: "ray-2".into(),
        models: vec!["ray-2".into(), "ray-flash-2".into()],
        url: "https://api.lumalabs.ai/dream-machine/v1/generations".into(),
        headers: vec![h("Authorization", "Bearer {key}"), h("Content-Type", "application/json")],
        body: r#"{"prompt":"{prompt}","model":"{model}","aspect_ratio":"{aspect}","duration":"{duration}s"}"#.into(),
        job_id_path: "id".into(),
        poll_url: "https://api.lumalabs.ai/dream-machine/v1/generations/{id}".into(),
        status_path: "state".into(),
        done_values: "completed".into(),
        fail_values: "failed".into(),
        result_path: "assets.video".into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "minimax_video".into(),
        name: "MiniMax Hailuo (Video)".into(),
        vendor: "MiniMax".into(),
        kind: AiKind::Video,
        pricing: Pricing::Paid,
        web_url: "https://hailuoai.video".into(),
        key_url: "https://www.minimax.io/platform".into(),
        key_id: "minimax".into(),
        env_var: "MINIMAX_API_KEY".into(),
        model: "MiniMax-Hailuo-02".into(),
        models: vec!["MiniMax-Hailuo-02".into()],
        url: "https://api.minimax.io/v1/video_generation".into(),
        headers: vec![
            h("Authorization", "Bearer {key}"),
            h("Content-Type", "application/json"),
        ],
        body: r#"{"model":"{model}","prompt":"{prompt}","duration":{duration}}"#.into(),
        job_id_path: "task_id".into(),
        poll_url: "https://api.minimax.io/v1/query/video_generation?task_id={id}".into(),
        status_path: "status".into(),
        done_values: "success".into(),
        fail_values: "fail,failed".into(),
        result_url: "https://api.minimax.io/v1/files/retrieve?file_id={$file_id}".into(),
        result_path: "file.download_url".into(),
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "replicate_video".into(),
        name: "Replicate (Video modelleri)".into(),
        vendor: "Replicate".into(),
        kind: AiKind::Video,
        pricing: Pricing::Paid,
        note: "Kling, Wan, Hailuo, Seedance gibi video modelleri. Model: sahip/model.".into(),
        web_url: "https://replicate.com/collections/text-to-video".into(),
        key_url: "https://replicate.com/account/api-tokens".into(),
        key_id: "replicate".into(),
        env_var: "REPLICATE_API_TOKEN".into(),
        model: "wan-video/wan-2.2-t2v-fast".into(),
        models: vec![
            "wan-video/wan-2.2-t2v-fast".into(),
            "kwaivgi/kling-v2.1".into(),
            "minimax/hailuo-02".into(),
            "bytedance/seedance-1-pro".into(),
        ],
        url: "https://api.replicate.com/v1/models/{model}/predictions".into(),
        headers: vec![
            h("Authorization", "Bearer {key}"),
            h("Content-Type", "application/json"),
        ],
        body: r#"{"input":{"prompt":"{prompt}","aspect_ratio":"{aspect}","duration":{duration}}}"#
            .into(),
        poll_url_path: "urls.get".into(),
        poll_url: "{poll}".into(),
        status_path: "status".into(),
        done_values: "succeeded".into(),
        fail_values: "failed,canceled".into(),
        result_path: "output".into(),
        timeout_min: 25,
        builtin: true,
        ..Default::default()
    });
    v.push(Provider {
        id: "fal_video".into(),
        name: "fal.ai (Video modelleri)".into(),
        vendor: "fal.ai".into(),
        kind: AiKind::Video,
        pricing: Pricing::Paid,
        note: "Kling, Veo, Wan, Hailuo, Seedance vb. Model: fal-ai/... uç noktası.".into(),
        web_url: "https://fal.ai/models?categories=text-to-video".into(),
        key_url: "https://fal.ai/dashboard/keys".into(),
        key_id: "fal".into(),
        env_var: "FAL_KEY".into(),
        model: "fal-ai/kling-video/v2.1/standard/text-to-video".into(),
        models: vec![
            "fal-ai/kling-video/v2.1/standard/text-to-video".into(),
            "fal-ai/wan/v2.2-a14b/text-to-video".into(),
            "fal-ai/minimax/hailuo-02/standard/text-to-video".into(),
        ],
        url: "https://queue.fal.run/{model}".into(),
        headers: vec![
            h("Authorization", "Key {key}"),
            h("Content-Type", "application/json"),
        ],
        body: r#"{"prompt":"{prompt}","aspect_ratio":"{aspect}","duration":"{duration}"}"#.into(),
        poll_url_path: "status_url".into(),
        poll_url: "{poll}".into(),
        status_path: "status".into(),
        done_values: "completed".into(),
        fail_values: "failed,error".into(),
        result_url_path: "response_url".into(),
        timeout_min: 25,
        builtin: true,
        ..Default::default()
    });

    // ======================= WEB ARAÇLARI (API'siz / tarayıcıda)
    v.push(web(
        "web_chatgpt",
        "ChatGPT",
        "OpenAI",
        AiKind::Image,
        Pricing::FreeTier,
        "https://chatgpt.com",
        "Ücretsiz hesapta günlük sınırlı görsel üretimi.",
    ));
    v.push(web(
        "web_gemini",
        "Google Gemini",
        "Google",
        AiKind::Both,
        Pricing::FreeTier,
        "https://gemini.google.com",
        "Görsel (Nano Banana) ve video üretimi; video için abonelik gerekebilir.",
    ));
    v.push(web(
        "web_flow",
        "Google Flow",
        "Google Labs",
        AiKind::Video,
        Pricing::FreeTier,
        "https://labs.google/fx/tools/flow",
        "Google'ın sinematik video aracı.",
    ));
    v.push(web("web_claude", "Claude", "Anthropic", AiKind::Image, Pricing::FreeTier, "https://claude.ai", "Claude doğrudan fotoğraf/video üretmez; SVG, diyagram, grafik ve HTML görseller hazırlar. İndirdiğiniz PNG/SVG'yi içe aktarabilirsiniz."));
    v.push(web(
        "web_copilot",
        "Microsoft Copilot / Bing Image Creator",
        "Microsoft",
        AiKind::Image,
        Pricing::Free,
        "https://www.bing.com/images/create",
        "Microsoft hesabıyla ücretsiz.",
    ));
    v.push(web(
        "web_meta",
        "Meta AI",
        "Meta",
        AiKind::Both,
        Pricing::Free,
        "https://www.meta.ai",
        "Ücretsiz görsel ve kısa video.",
    ));
    v.push(web(
        "web_grok",
        "Grok Imagine",
        "xAI",
        AiKind::Both,
        Pricing::FreeTier,
        "https://grok.com/imagine",
        "Görsel ve sesli video.",
    ));
    v.push(web(
        "web_midjourney",
        "Midjourney",
        "Midjourney",
        AiKind::Both,
        Pricing::Paid,
        "https://www.midjourney.com/imagine",
        "Resmi API'si yoktur; web üzerinden kullanılır.",
    ));
    v.push(web(
        "web_leonardo",
        "Leonardo.Ai",
        "Leonardo",
        AiKind::Both,
        Pricing::FreeTier,
        "https://app.leonardo.ai",
        "Günlük ücretsiz jeton.",
    ));
    v.push(web(
        "web_ideogram",
        "Ideogram",
        "Ideogram",
        AiKind::Image,
        Pricing::FreeTier,
        "https://ideogram.ai",
        "Yazılı görsellerde güçlü.",
    ));
    v.push(web(
        "web_firefly",
        "Adobe Firefly",
        "Adobe",
        AiKind::Both,
        Pricing::FreeTier,
        "https://firefly.adobe.com",
        "Ticari kullanım için güvenli içerik.",
    ));
    v.push(web(
        "web_canva",
        "Canva AI",
        "Canva",
        AiKind::Both,
        Pricing::FreeTier,
        "https://www.canva.com/ai-image-generator/",
        "",
    ));
    v.push(web(
        "web_krea",
        "Krea",
        "Krea AI",
        AiKind::Both,
        Pricing::FreeTier,
        "https://www.krea.ai",
        "Birçok modeli tek yerde sunar.",
    ));
    v.push(web(
        "web_freepik",
        "Freepik AI",
        "Freepik",
        AiKind::Both,
        Pricing::FreeTier,
        "https://www.freepik.com/ai",
        "",
    ));
    v.push(web(
        "web_runway",
        "Runway",
        "Runway",
        AiKind::Both,
        Pricing::FreeTier,
        "https://app.runwayml.com",
        "Başlangıç kredisi verilir.",
    ));
    v.push(web(
        "web_luma",
        "Luma Dream Machine",
        "Luma AI",
        AiKind::Both,
        Pricing::FreeTier,
        "https://dream-machine.lumalabs.ai",
        "",
    ));
    v.push(web(
        "web_kling",
        "Kling AI",
        "Kuaishou",
        AiKind::Both,
        Pricing::FreeTier,
        "https://app.klingai.com",
        "Günlük ücretsiz kredi.",
    ));
    v.push(web(
        "web_hailuo",
        "Hailuo AI",
        "MiniMax",
        AiKind::Video,
        Pricing::FreeTier,
        "https://hailuoai.video",
        "",
    ));
    v.push(web(
        "web_pika",
        "Pika",
        "Pika Labs",
        AiKind::Video,
        Pricing::FreeTier,
        "https://pika.art",
        "",
    ));
    v.push(web(
        "web_pixverse",
        "PixVerse",
        "PixVerse",
        AiKind::Video,
        Pricing::FreeTier,
        "https://app.pixverse.ai",
        "",
    ));
    v.push(web(
        "web_vidu",
        "Vidu",
        "ShengShu",
        AiKind::Video,
        Pricing::FreeTier,
        "https://www.vidu.com",
        "",
    ));
    v.push(web(
        "web_higgsfield",
        "Higgsfield",
        "Higgsfield AI",
        AiKind::Both,
        Pricing::FreeTier,
        "https://higgsfield.ai",
        "",
    ));
    v.push(web(
        "web_comfyui",
        "ComfyUI (yerel)",
        "Kendi bilgisayarınız",
        AiKind::Both,
        Pricing::Local,
        "http://127.0.0.1:8188",
        "Yerel ComfyUI arayüzü; çıktı klasöründen içe aktarın.",
    ));
    v
}

// ------------------------------------------------------------------ şablon doldurma
#[derive(Clone, Copy, PartialEq)]
enum Esc {
    Raw,
    Json,
    Url,
}

fn json_escape(s: &str) -> String {
    let q = serde_json::to_string(s).unwrap_or_default();
    // Yalnızca serde_json'un eklediği sarmalayıcı tırnakları kaldır. `trim_matches`
    // kullanmak, metin tırnakla bitiyorsa kaçış tırnağını da silip JSON'u bozuyordu.
    if q.len() >= 2 && q.starts_with('"') && q.ends_with('"') {
        q[1..q.len() - 1].to_string()
    } else {
        q
    }
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 {
        a.max(1)
    } else {
        gcd(b, a % b)
    }
}

/// Genişlik/yükseklikten en yakın standart en-boy oranı.
pub fn aspect_of(w: u32, h: u32) -> (u32, u32) {
    let (w, h) = (w.max(1), h.max(1));
    let r = w as f64 / h as f64;
    let std: [(u32, u32); 9] = [
        (1, 1),
        (16, 9),
        (9, 16),
        (4, 3),
        (3, 4),
        (3, 2),
        (2, 3),
        (21, 9),
        (9, 21),
    ];
    let mut best = (1, 1);
    let mut diff = f64::MAX;
    for (a, b) in std {
        let d = (r - a as f64 / b as f64).abs();
        if d < diff {
            diff = d;
            best = (a, b);
        }
    }
    if diff > 0.05 {
        let g = gcd(w, h);
        return (w / g, h / g);
    }
    best
}

fn random_seed() -> String {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(42);
    ((n ^ (n >> 17)) % 2_000_000_000).to_string()
}

fn fill(t: &str, p: &GenParams, ctx: &[(&str, String)], last: Option<&Value>, esc: Esc) -> String {
    let enc = |s: &str| -> String {
        match esc {
            Esc::Raw => s.to_string(),
            Esc::Json => json_escape(s),
            Esc::Url => url_encode(s),
        }
    };
    let (aw, ah) = aspect_of(p.width, p.height);
    let seed = if p.seed.trim().is_empty() {
        random_seed()
    } else {
        p.seed.trim().to_string()
    };
    let mut s = t.to_string();
    let pairs: Vec<(&str, String)> = vec![
        ("{prompt}", enc(&p.prompt)),
        ("{negative}", enc(&p.negative)),
        ("{model}", p.model.clone()),
        ("{width}", p.width.to_string()),
        ("{height}", p.height.to_string()),
        ("{size}", format!("{}x{}", p.width, p.height)),
        ("{wxh_colon}", format!("{}:{}", p.width, p.height)),
        ("{aspect}", format!("{aw}:{ah}")),
        ("{aspect_x}", format!("{aw}x{ah}")),
        (
            "{orient}",
            if p.width >= p.height {
                "16:9".to_string()
            } else {
                "9:16".to_string()
            },
        ),
        ("{duration}", p.duration.to_string()),
        ("{seed}", seed),
        ("{key}", p.key.clone()),
    ];
    for (k, v) in pairs.iter().chain(ctx.iter()) {
        if s.contains(k) {
            s = s.replace(k, v);
        }
    }
    // {$yol} — son JSON yanıtından değer
    if let Some(v) = last {
        while let Some(start) = s.find("{$") {
            let Some(rel_end) = s[start..].find('}') else {
                break;
            };
            let end = start + rel_end;
            let path = s[start + 2..end].to_string();
            let val = get_path(v, &path).map(value_text).unwrap_or_default();
            s.replace_range(start..=end, &val);
        }
    }
    s
}

// ------------------------------------------------------------------ JSON yardımcıları
/// `a.b.0.c` biçimindeki yolu izler.
pub fn get_path<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    let path = path.trim();
    if path.is_empty() {
        return Some(v);
    }
    let mut cur = v;
    for part in path.split('.') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        cur = match cur {
            Value::Array(a) => {
                let idx: i64 = part.parse().ok()?;
                let idx = if idx < 0 { a.len() as i64 + idx } else { idx };
                a.get(usize::try_from(idx).ok()?)?
            }
            Value::Object(m) => m.get(part)?,
            _ => return None,
        };
    }
    Some(cur)
}

fn value_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn in_list(value: &str, list: &str) -> bool {
    let v = value.trim().to_ascii_lowercase();
    !v.is_empty() && list.split(',').any(|x| x.trim().to_ascii_lowercase() == v)
}

fn looks_base64(s: &str) -> bool {
    s.len() > 200
        && s.bytes().take(400).all(|b| {
            b.is_ascii_alphanumeric()
                || b == b'+'
                || b == b'/'
                || b == b'='
                || b == b'\n'
                || b == b'\r'
        })
}

fn looks_url(s: &str) -> bool {
    s.starts_with("https://") || s.starts_with("http://")
}

/// JSON içinde sonucu (base64 veri, data: URL veya medya adresi) otomatik bulur.
fn auto_find(v: &Value) -> Option<String> {
    const URL_KEYS: [&str; 10] = [
        "url",
        "uri",
        "video",
        "image",
        "sample",
        "output",
        "download_url",
        "video_url",
        "image_url",
        "file",
    ];
    const B64_KEYS: [&str; 6] = [
        "b64_json",
        "data",
        "bytesBase64Encoded",
        "base64",
        "image",
        "video",
    ];
    let mut b64: Option<String> = None;
    let mut url_named: Option<String> = None;
    let mut url_any: Option<String> = None;
    fn walk(
        v: &Value,
        key: &str,
        b64: &mut Option<String>,
        url_named: &mut Option<String>,
        url_any: &mut Option<String>,
    ) {
        match v {
            Value::String(s) => {
                if s.starts_with("data:") && s.contains(";base64,") {
                    if b64.is_none() {
                        *b64 = Some(s.clone());
                    }
                } else if looks_base64(s) && B64_KEYS.contains(&key) {
                    if b64.is_none() {
                        *b64 = Some(s.clone());
                    }
                } else if looks_url(s) {
                    if URL_KEYS.contains(&key) && url_named.is_none() {
                        *url_named = Some(s.clone());
                    } else if url_any.is_none() && is_media_url(s) {
                        *url_any = Some(s.clone());
                    }
                }
            }
            Value::Array(a) => {
                for x in a {
                    walk(x, key, b64, url_named, url_any);
                }
            }
            Value::Object(m) => {
                for (k, x) in m {
                    walk(x, k.as_str(), b64, url_named, url_any);
                }
            }
            _ => {}
        }
    }
    walk(v, "", &mut b64, &mut url_named, &mut url_any);
    b64.or(url_named).or(url_any)
}

fn is_media_url(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    let path = l.split('?').next().unwrap_or("");
    [
        ".png", ".jpg", ".jpeg", ".webp", ".gif", ".mp4", ".webm", ".mov",
    ]
    .iter()
    .any(|e| path.ends_with(e))
}

fn error_message(body: &[u8]) -> String {
    let text = String::from_utf8_lossy(body);
    if let Ok(v) = serde_json::from_str::<Value>(&text) {
        for p in [
            "error.message",
            "error",
            "message",
            "detail",
            "details",
            "failure",
            "base_resp.status_msg",
            "errors.0",
        ] {
            if let Some(x) = get_path(&v, p) {
                let t = value_text(x);
                if !t.trim().is_empty() {
                    return shorten(&t, 500);
                }
            }
        }
    }
    shorten(text.trim(), 500)
}

fn shorten(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let t: String = s.chars().take(n).collect();
        format!("{t}…")
    }
}

// ------------------------------------------------------------------ base64
pub fn b64_decode(s: &str) -> Result<Vec<u8>, String> {
    let s = match s.find(";base64,") {
        Some(i) if s.starts_with("data:") => &s[i + 8..],
        _ => s,
    };
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits = 0u32;
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            b'\n' | b'\r' | b' ' | b'\t' => continue,
            _ => return Err("Geçersiz base64 verisi.".into()),
        } as u32;
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    if out.is_empty() {
        return Err("Boş base64 verisi.".into());
    }
    Ok(out)
}

// ------------------------------------------------------------------ dosya türü
/// Bayt imzasından uzantı tahmini.
pub fn sniff_ext(data: &[u8]) -> Option<&'static str> {
    if data.len() < 12 {
        return None;
    }
    if data.starts_with(&[0x89, b'P', b'N', b'G']) {
        return Some("png");
    }
    if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("jpg");
    }
    if &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        return Some("webp");
    }
    if data.starts_with(b"GIF8") {
        return Some("gif");
    }
    if &data[4..8] == b"ftyp" {
        let brand = &data[8..12];
        if brand == b"qt  " {
            return Some("mov");
        }
        return Some("mp4");
    }
    if data.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        return Some("webm");
    }
    let head = String::from_utf8_lossy(&data[..data.len().min(256)]).to_ascii_lowercase();
    if head.contains("<svg") {
        return Some("svg");
    }
    None
}

pub fn is_video_path(p: &str) -> bool {
    let l = p.to_ascii_lowercase();
    [".mp4", ".webm", ".mov", ".mkv", ".avi", ".m4v"]
        .iter()
        .any(|e| l.ends_with(e))
}

pub fn is_image_path(p: &str) -> bool {
    let l = p.to_ascii_lowercase();
    [
        ".png", ".jpg", ".jpeg", ".webp", ".bmp", ".gif", ".tif", ".tiff",
    ]
    .iter()
    .any(|e| l.ends_with(e))
}

pub fn is_media_path(p: &str) -> bool {
    is_video_path(p) || is_image_path(p) || p.to_ascii_lowercase().ends_with(".svg")
}

// ------------------------------------------------------------------ HTTP (curl.exe)
struct HttpResp {
    code: u16,
    ctype: String,
    body: Vec<u8>,
}

enum ReqBody {
    Raw(String),
    Form(Vec<(String, String)>),
}

fn curl_bin() -> &'static str {
    if cfg!(windows) {
        "curl.exe"
    } else {
        "curl"
    }
}

/// curl.exe kullanılabilir mi?
pub fn curl_available() -> bool {
    util::cmd(curl_bin())
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn http(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<ReqBody>,
    timeout_s: u64,
) -> Result<HttpResp, String> {
    let out_path = util::unique_temp("aiout");
    let mut tmp_body: Option<PathBuf> = None;
    let mut c = util::cmd(curl_bin());
    c.arg("-sS")
        .arg("-L")
        .arg("--connect-timeout")
        .arg("30")
        .arg("--max-time")
        .arg(timeout_s.max(10).to_string())
        .arg("-o")
        .arg(&out_path)
        .arg("-w")
        .arg("%{http_code}|%{content_type}");
    let m = method.trim().to_ascii_uppercase();
    if !m.is_empty() && m != "GET" {
        c.arg("-X").arg(&m);
    }
    for (k, v) in headers {
        if !k.trim().is_empty() {
            c.arg("-H").arg(format!("{}: {}", k.trim(), v.trim()));
        }
    }
    match body {
        Some(ReqBody::Raw(text)) => {
            let p = util::unique_temp("aibody");
            std::fs::write(&p, text.as_bytes())
                .map_err(|e| format!("Geçici dosya yazılamadı: {e}"))?;
            c.arg("--data-binary").arg(format!("@{}", p.display()));
            tmp_body = Some(p);
        }
        Some(ReqBody::Form(fields)) => {
            for (k, v) in fields {
                if k.trim().is_empty() {
                    continue;
                }
                if let Some(path) = v.strip_prefix("@dosya:") {
                    c.arg("-F").arg(format!("{}=@{}", k.trim(), path.trim()));
                } else {
                    c.arg("--form-string").arg(format!("{}={}", k.trim(), v));
                }
            }
        }
        None => {}
    }
    c.arg(url);
    let output = c
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .output()
        .map_err(|e| {
            format!("curl çalıştırılamadı ({e}). Windows 10/11'de curl.exe yerleşik gelir.")
        })?;
    if let Some(p) = tmp_body {
        let _ = std::fs::remove_file(p);
    }
    let body_bytes = std::fs::read(&out_path).unwrap_or_default();
    let _ = std::fs::remove_file(&out_path);
    let meta = String::from_utf8_lossy(&output.stdout).to_string();
    let mut it = meta.trim().splitn(2, '|');
    let code: u16 = it.next().unwrap_or("0").trim().parse().unwrap_or(0);
    let ctype = it.next().unwrap_or("").trim().to_ascii_lowercase();
    if !output.status.success() && code == 0 {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        let hint = match output.status.code() {
            Some(6) => " (sunucu adı çözülemedi — internet bağlantınızı kontrol edin)",
            Some(7) => " (sunucuya bağlanılamadı — yerel sunucu çalışıyor mu?)",
            Some(28) => " (zaman aşımı)",
            _ => "",
        };
        return Err(format!(
            "Bağlantı hatası{hint}: {}",
            util::last_error_lines(&err, 3)
        ));
    }
    Ok(HttpResp {
        code,
        ctype,
        body: body_bytes,
    })
}

fn is_media_resp(r: &HttpResp) -> bool {
    r.ctype.starts_with("image/")
        || r.ctype.starts_with("video/")
        || r.ctype == "application/octet-stream" && sniff_ext(&r.body).is_some()
        || (!r.ctype.contains("json")
            && !r.ctype.starts_with("text/")
            && sniff_ext(&r.body).is_some())
}

// ------------------------------------------------------------------ üretim
pub enum AiEvent {
    Status(String),
    /// Başarılı: (dosya, video küçük resmi)
    Done(Result<(PathBuf, Option<PathBuf>), String>),
}

/// Üretimi arka planda başlatır.
pub fn spawn(
    p: Provider,
    params: GenParams,
    out_dir: PathBuf,
    cancel: Arc<AtomicBool>,
) -> mpsc::Receiver<AiEvent> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let res = run(&p, &params, &out_dir, &cancel, &tx).map(|path| {
            let thumb = if is_video_path(&path.to_string_lossy()) {
                video_thumb(&path)
            } else {
                None
            };
            (path, thumb)
        });
        let _ = tx.send(AiEvent::Done(res));
    });
    rx
}

fn status(tx: &mpsc::Sender<AiEvent>, s: impl Into<String>) {
    let _ = tx.send(AiEvent::Status(s.into()));
}

fn sleep_cancellable(secs: u64, cancel: &AtomicBool) -> bool {
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    !cancel.load(Ordering::Relaxed)
}

fn check_ok(r: &HttpResp, stage: &str) -> Result<(), String> {
    if (200..300).contains(&r.code) {
        Ok(())
    } else {
        let hint = match r.code {
            401 | 403 => "\nAPI anahtarını ve hesap yetkisini kontrol edin.",
            402 => "\nHesapta yeterli kredi/bakiye yok.",
            404 => "\nAdres veya model adı hatalı olabilir; sağlayıcı şablonunu kontrol edin.",
            429 => "\nİstek sınırına ulaşıldı; biraz bekleyip tekrar deneyin.",
            _ => "",
        };
        Err(format!(
            "{stage}: HTTP {}\n{}{hint}",
            r.code,
            error_message(&r.body)
        ))
    }
}

fn run(
    p: &Provider,
    params: &GenParams,
    out_dir: &Path,
    cancel: &AtomicBool,
    tx: &mpsc::Sender<AiEvent>,
) -> Result<PathBuf, String> {
    if p.mode == AiMode::Web {
        return Err("Bu araç web üzerinden kullanılır.".into());
    }
    if p.url.trim().is_empty() {
        return Err("Sağlayıcı adresi boş.".into());
    }
    if p.needs_key && params.key.trim().is_empty() {
        return Err(format!("{} için API anahtarı gerekli.", p.name));
    }
    let timeout_s = (p.timeout_min.max(1) as u64) * 60;
    let started = Instant::now();
    let headers: Vec<(String, String)> = p
        .headers
        .iter()
        .map(|(k, v)| (k.clone(), fill(v, params, &[], None, Esc::Raw)))
        .collect();
    let url = fill(&p.url, params, &[], None, Esc::Url);
    let body = match p.body_type {
        BodyType::Json => Some(ReqBody::Raw(fill(&p.body, params, &[], None, Esc::Json))),
        BodyType::Multipart => {
            let mut fields = Vec::new();
            for line in p.body.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    let val = fill(v, params, &[], None, Esc::Raw);
                    if val.trim().is_empty() {
                        continue; // boş alanları (ör. negatif prompt) gönderme
                    }
                    fields.push((k.trim().to_string(), val));
                }
            }
            Some(ReqBody::Form(fields))
        }
        BodyType::None => None,
    };
    status(tx, format!("{} — istek gönderiliyor…", p.name));
    let method = if p.method.trim().is_empty() {
        "POST"
    } else {
        p.method.trim()
    };
    let r = http(method, &url, &headers, body, timeout_s)?;
    if cancel.load(Ordering::Relaxed) {
        return Err("İptal edildi.".into());
    }
    check_ok(&r, "İstek reddedildi")?;
    if is_media_resp(&r) {
        return save_bytes(&r.body, out_dir, Some(&r.ctype));
    }
    let submit: Value = serde_json::from_slice(&r.body).map_err(|_| {
        format!(
            "Yanıt anlaşılamadı:\n{}",
            shorten(&String::from_utf8_lossy(&r.body), 400)
        )
    })?;
    let mut last = submit.clone();

    if p.is_async() {
        let id = get_path(&submit, &p.job_id_path)
            .filter(|_| !p.job_id_path.trim().is_empty())
            .map(value_text)
            .unwrap_or_default();
        let poll = get_path(&submit, &p.poll_url_path)
            .filter(|_| !p.poll_url_path.trim().is_empty())
            .map(value_text)
            .unwrap_or_default();
        let ctx: Vec<(&str, String)> = vec![("{id}", id.clone()), ("{poll}", poll.clone())];
        let poll_target = if p.poll_url.trim().is_empty() {
            poll.clone()
        } else {
            fill(&p.poll_url, params, &ctx, Some(&submit), Esc::Raw)
        };
        if poll_target.trim().is_empty() {
            return Err(format!(
                "İş kimliği/yoklama adresi yanıtta bulunamadı.\nYanıt: {}",
                shorten(&submit.to_string(), 400)
            ));
        }
        let already = !p.status_path.trim().is_empty()
            && get_path(&submit, &p.status_path)
                .map(|s| in_list(&value_text(s), &p.done_values))
                .unwrap_or(false);
        if !already {
            loop {
                let el = started.elapsed().as_secs();
                if el > timeout_s {
                    return Err(format!(
                        "Zaman aşımı ({} dk). Sonuç sağlayıcının panelinde hazır olabilir.",
                        p.timeout_min
                    ));
                }
                if !sleep_cancellable(if el < 20 { 3 } else { 5 }, cancel) {
                    return Err("İptal edildi.".into());
                }
                let pr = http("GET", &poll_target, &headers, None, 120)?;
                check_ok(&pr, "Durum sorgulanamadı")?;
                if is_media_resp(&pr) {
                    return save_bytes(&pr.body, out_dir, Some(&pr.ctype));
                }
                let pv: Value = match serde_json::from_slice(&pr.body) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                let st = get_path(&pv, &p.status_path)
                    .map(value_text)
                    .unwrap_or_default();
                if in_list(&st, &p.fail_values) {
                    return Err(format!(
                        "Üretim başarısız ({st}).\n{}",
                        error_message(&pr.body)
                    ));
                }
                let done = if p.status_path.trim().is_empty() {
                    !p.result_path.trim().is_empty()
                        && get_path(&pv, &p.result_path)
                            .map(|x| !x.is_null())
                            .unwrap_or(false)
                } else {
                    in_list(&st, &p.done_values)
                };
                last = pv;
                if done {
                    break;
                }
                let pct = ["progress", "percent", "progress_percent"]
                    .iter()
                    .find_map(|k| get_path(&last, k).and_then(|x| x.as_f64()))
                    .map(|f| {
                        if f <= 1.0 {
                            format!(" %{:.0}", f * 100.0)
                        } else {
                            format!(" %{f:.0}")
                        }
                    })
                    .unwrap_or_default();
                let st_txt = if st.is_empty() {
                    "işleniyor".to_string()
                } else {
                    st.clone()
                };
                status(
                    tx,
                    format!(
                        "{} — {st_txt}{pct} · {} sn",
                        p.name,
                        started.elapsed().as_secs()
                    ),
                );
            }
        }
        // İş bitti: sonucu ayrı adresten almak gerekiyorsa
        let res_url_from_submit = get_path(&submit, &p.result_url_path)
            .filter(|_| !p.result_url_path.trim().is_empty())
            .map(value_text)
            .unwrap_or_default();
        let res_target = if !p.result_url.trim().is_empty() {
            fill(&p.result_url, params, &ctx, Some(&last), Esc::Raw)
        } else {
            res_url_from_submit
        };
        if !res_target.trim().is_empty() {
            status(tx, format!("{} — sonuç alınıyor…", p.name));
            let rr = http("GET", &res_target, &headers, None, 300)?;
            check_ok(&rr, "Sonuç alınamadı")?;
            if is_media_resp(&rr) {
                return save_bytes(&rr.body, out_dir, Some(&rr.ctype));
            }
            last = serde_json::from_slice(&rr.body)
                .map_err(|_| "Sonuç yanıtı anlaşılamadı.".to_string())?;
        }
    }

    // Sonucu çıkar
    let found: Option<String> = if p.result_path.trim().is_empty() {
        auto_find(&last)
    } else {
        match get_path(&last, &p.result_path) {
            Some(Value::String(s)) => Some(s.clone()),
            Some(Value::Array(a)) => a.iter().find_map(|x| match x {
                Value::String(s) => Some(s.clone()),
                other => auto_find(other),
            }),
            Some(other) => auto_find(other),
            None => auto_find(&last),
        }
    };
    let Some(found) = found else {
        return Err(format!(
            "Yanıtta görsel/video bulunamadı.\nYanıt: {}",
            shorten(&last.to_string(), 500)
        ));
    };
    if looks_url(&found) {
        status(tx, format!("{} — dosya indiriliyor…", p.name));
        let dl_headers: Vec<(String, String)> = if p.download_auth {
            headers.clone()
        } else {
            Vec::new()
        };
        let dr = http("GET", &found, &dl_headers, None, 600)?;
        check_ok(&dr, "Dosya indirilemedi")?;
        save_bytes(&dr.body, out_dir, Some(&dr.ctype))
    } else {
        let bytes = b64_decode(&found)?;
        let ctype = found
            .strip_prefix("data:")
            .and_then(|s| s.split(';').next())
            .map(|s| s.to_string());
        save_bytes(&bytes, out_dir, ctype.as_deref())
    }
}

fn save_bytes(data: &[u8], out_dir: &Path, ctype: Option<&str>) -> Result<PathBuf, String> {
    if data.len() < 64 {
        return Err("Boş veya bozuk dosya alındı.".into());
    }
    let ext = sniff_ext(data)
        .or_else(|| {
            let c = ctype.unwrap_or("");
            if c.contains("png") {
                Some("png")
            } else if c.contains("jpeg") || c.contains("jpg") {
                Some("jpg")
            } else if c.contains("webp") {
                Some("webp")
            } else if c.contains("mp4") {
                Some("mp4")
            } else if c.contains("webm") {
                Some("webm")
            } else {
                None
            }
        })
        .ok_or_else(|| format!("Alınan veri görsel/video değil:\n{}", error_message(data)))?;
    std::fs::create_dir_all(out_dir).map_err(|e| format!("Klasör oluşturulamadı: {e}"))?;
    let mut path = out_dir.join(format!("ai_{}.{}", util::stamp(), ext));
    let mut n = 2;
    while path.exists() {
        path = out_dir.join(format!("ai_{}_{}.{}", util::stamp(), n, ext));
        n += 1;
    }
    std::fs::write(&path, data).map_err(|e| format!("Dosya kaydedilemedi: {e}"))?;
    Ok(path)
}

/// Video için küçük resim (ffmpeg ile ilk karelerden).
pub fn video_thumb(path: &Path) -> Option<PathBuf> {
    let out = util::unique_temp("png");
    let args: Vec<String> = vec![
        "-y".into(),
        "-ss".into(),
        "0.5".into(),
        "-i".into(),
        path.to_string_lossy().to_string(),
        "-frames:v".into(),
        "1".into(),
        "-vf".into(),
        "scale=320:-2".into(),
        out.to_string_lossy().to_string(),
    ];
    if util::ffmpeg_ok(&args).is_ok() && out.exists() {
        Some(out)
    } else {
        None
    }
}

/// Bir klasörde, belirtilen zamandan sonra oluşmuş/değişmiş medya dosyalarını bulur.
pub fn new_media_since(dir: &Path, since: std::time::SystemTime) -> Vec<PathBuf> {
    let mut out: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            let s = p.to_string_lossy().to_string();
            if !p.is_file() || !is_media_path(&s) {
                continue;
            }
            let Ok(meta) = e.metadata() else { continue };
            let t = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
            if t >= since && meta.len() > 0 {
                out.push((t, p));
            }
        }
    }
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out.into_iter().map(|(_, p)| p).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_and_fill() {
        let v: Value =
            serde_json::from_str(r#"{"data":[{"url":"https://x/y.png"}],"a":{"b":5}}"#).unwrap();
        assert_eq!(
            get_path(&v, "data.0.url").map(value_text).unwrap(),
            "https://x/y.png"
        );
        assert_eq!(get_path(&v, "a.b").map(value_text).unwrap(), "5");
        let p = GenParams {
            prompt: "kedi \"uçan\"".into(),
            width: 1280,
            height: 720,
            duration: 5,
            model: "m".into(),
            ..Default::default()
        };
        let s = fill(
            r#"{"p":"{prompt}","r":"{aspect}","x":"{$a.b}"}"#,
            &p,
            &[],
            Some(&v),
            Esc::Json,
        );
        assert_eq!(s, r#"{"p":"kedi \"uçan\"","r":"16:9","x":"5"}"#);
        assert_eq!(
            fill("{prompt}", &p, &[], None, Esc::Url),
            "kedi%20%22u%C3%A7an%22"
        );
    }

    #[test]
    fn auto_and_b64() {
        let v: Value =
            serde_json::from_str(r#"{"out":{"video":{"url":"https://cdn/x.mp4?sig=1"}}}"#).unwrap();
        assert_eq!(auto_find(&v).unwrap(), "https://cdn/x.mp4?sig=1");
        assert_eq!(b64_decode("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(aspect_of(1024, 1024), (1, 1));
        assert_eq!(aspect_of(720, 1280), (9, 16));
    }
}
