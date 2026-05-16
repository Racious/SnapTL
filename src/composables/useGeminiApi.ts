import { invoke } from "@tauri-apps/api/core";
import { useAuthStore } from "../stores/auth";

export function useGeminiApi() {
  const auth = useAuthStore();

  async function ocrAndTranslate(
    imageBase64: string,
    mimeType: string,
    targetLang: string
  ): Promise<{ original: string; translated: string }> {
    if (!auth.apiKey) throw new Error("尚未設定 API Key");

    return invoke<{ original: string; translated: string }>("call_gemini_ocr_translate", {
      apiKey: auth.apiKey,
      imageBase64,
      mimeType,
      targetLang,
    });
  }

  return { ocrAndTranslate };
}
