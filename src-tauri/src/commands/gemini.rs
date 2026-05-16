use serde::{Deserialize, Serialize};

const FALLBACK_MODELS: &[&str] = &[
    "gemini-2.5-flash",        // best OCR quality,   20 RPD
    "gemini-3.1-flash-lite",   // good quota,        500 RPD
    "gemini-3.0-flash",        // fallback,           20 RPD
    "gemini-2.5-flash-lite",   // last resort,        20 RPD
];

#[derive(Debug, Serialize, Deserialize)]
pub struct OcrResult {
    pub original: String,
    pub translated: String,
    pub model_used: String,
}

#[derive(Serialize)]
struct GeminiRequest {
    contents: Vec<Content>,
    #[serde(rename = "generationConfig")]
    generation_config: GenerationConfig,
}

#[derive(Serialize)]
struct Content {
    role: &'static str,
    parts: Vec<Part>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Part {
    Text { text: String },
    InlineData { inline_data: InlineData },
}

#[derive(Serialize)]
struct InlineData {
    mime_type: String,
    data: String,
}

#[derive(Serialize)]
struct GenerationConfig {
    temperature: f32,
    #[serde(rename = "maxOutputTokens")]
    max_output_tokens: u32,
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Vec<Candidate>,
}

#[derive(Deserialize)]
struct Candidate {
    content: CandidateContent,
}

#[derive(Deserialize)]
struct CandidateContent {
    parts: Vec<TextPart>,
}

#[derive(Deserialize)]
struct TextPart {
    text: String,
}

#[tauri::command]
pub async fn call_gemini_ocr_translate(
    api_key: String,
    image_base64: String,
    mime_type: String,
    target_lang: String,
    glossary: Option<String>,
) -> Result<OcrResult, String> {
    let glossary_block = glossary
        .filter(|s| !s.trim().is_empty())
        .map(|s| format!("\n\n【固定詞彙表】（翻譯時必須優先採用以下對應，不可更改）：\n{s}"))
        .unwrap_or_default();

    let prompt = format!(
        "請仔細辨識圖片中的所有文字（包含對話框、旁白、音效字等），並翻譯成{target_lang}。{glossary_block}\n\n\
        輸出格式（嚴格遵守，不要加入多餘說明）：\n\
        【原文】\n\
        （辨識到的所有文字，每個文字區塊各佔一行）\n\
        【譯文】\n\
        （對應的翻譯，保持相同順序）"
    );

    let request = GeminiRequest {
        contents: vec![Content {
            role: "user",
            parts: vec![
                Part::InlineData {
                    inline_data: InlineData {
                        mime_type,
                        data: image_base64,
                    },
                },
                Part::Text { text: prompt },
            ],
        }],
        generation_config: GenerationConfig {
            temperature: 0.2,
            max_output_tokens: 4096,
        },
    };

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    let mut last_error = String::new();

    for &model in FALLBACK_MODELS {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent?key={api_key}"
        );

        let resp = match client.post(&url).json(&request).send().await {
            Ok(r) => r,
            Err(e) if e.is_timeout() => {
                last_error = format!("{model} 請求逾時（30秒），切換備用模型…");
                continue;
            }
            Err(e) => { last_error = format!("網路請求失敗：{e}"); continue; }
        };

        let status = resp.status();

        if status.as_u16() == 429 {
            // quota exhausted for this model, try next
            last_error = format!("{model} 今日額度已用完，切換備用模型…");
            continue;
        }

        if status.as_u16() == 401 || status.as_u16() == 403 {
            return Err("API Key 無效或已失效，請至設定重新輸入正確的 API Key。".into());
        }

        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            last_error = format!("Gemini API 錯誤 {status}：{text}");
            continue;
        }

        let gemini_resp: GeminiResponse = resp
            .json()
            .await
            .map_err(|e| format!("解析回應失敗：{e}"))?;

        let raw_text = gemini_resp
            .candidates
            .first()
            .and_then(|c| c.content.parts.first())
            .map(|p| p.text.clone())
            .unwrap_or_default();

        let mut result = parse_ocr_response(&raw_text)?;
        result.model_used = model.to_string();
        return Ok(result);
    }

    Err(format!(
        "所有備用模型今日額度皆已用完，額度將於太平洋時間午夜重置。\n詳細：{last_error}"
    ))
}

fn parse_ocr_response(text: &str) -> Result<OcrResult, String> {
    let orig_marker = "【原文】";
    let trans_marker = "【譯文】";

    let orig_start = text.find(orig_marker).map(|i| i + orig_marker.len());
    let trans_start = text.find(trans_marker).map(|i| i + trans_marker.len());

    match (orig_start, trans_start) {
        (Some(o), Some(t)) if o < t => Ok(OcrResult {
            original: text[o..text.find(trans_marker).unwrap()].trim().to_string(),
            translated: text[t..].trim().to_string(),
            model_used: String::new(), // filled by caller
        }),
        _ => Ok(OcrResult {
            original: text.trim().to_string(),
            translated: String::new(),
            model_used: String::new(),
        }),
    }
}
