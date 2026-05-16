import { defineStore } from "pinia";
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";

export const useAuthStore = defineStore("auth", () => {
  const apiKey = ref<string | null>(null);
  const isLoggedIn = computed(() => !!apiKey.value);

  async function loadFromStore() {
    try {
      const key = await invoke<string | null>("load_api_key");
      if (key) apiKey.value = key;
    } catch {
      // no stored key
    }
  }

  async function setApiKey(key: string) {
    await invoke("save_api_key", { apiKey: key });
    apiKey.value = key;
  }

  async function logout() {
    await invoke("clear_api_key");
    apiKey.value = null;
  }

  return { apiKey, isLoggedIn, loadFromStore, setApiKey, logout };
});
