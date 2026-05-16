import { defineStore } from "pinia";
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useAuthStore } from "./auth";
import { useGlossaryStore } from "./glossary";

export const useOcrStore = defineStore("ocr", () => {
  const imageSrc = ref<string | null>(null);
  const imageBase64 = ref<string | null>(null);
  const imageMime = ref<string>("image/jpeg");
  const originalText = ref("");
  const translatedText = ref("");
  const isLoading = ref(false);
  const targetLang = ref("繁體中文");
  const error = ref<string | null>(null);
  const modelUsed = ref<string | null>(null);

  async function processImage(base64: string, mime: string, dataUrl: string) {
    const auth = useAuthStore();
    const glossaryStore = useGlossaryStore();
    if (!auth.apiKey) throw new Error("尚未設定 API Key");

    imageSrc.value = dataUrl;
    imageBase64.value = base64;
    imageMime.value = mime;
    isLoading.value = true;
    error.value = null;
    originalText.value = "";
    translatedText.value = "";

    try {
      const glossaryText = glossaryStore.toPromptText();
      const result = await invoke<{ original: string; translated: string; model_used: string }>(
        "call_gemini_ocr_translate",
        {
          apiKey: auth.apiKey,
          imageBase64: base64,
          mimeType: mime,
          targetLang: targetLang.value,
          glossary: glossaryText || null,
        }
      );
      originalText.value = result.original;
      translatedText.value = result.translated;
      modelUsed.value = result.model_used || null;
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function translateOnly() {
    if (!imageBase64.value) return;
    await processImage(imageBase64.value, imageMime.value, imageSrc.value!);
  }

  return {
    imageSrc, imageBase64, imageMime,
    originalText, translatedText,
    isLoading, targetLang, error, modelUsed,
    processImage, translateOnly,
  };
});
