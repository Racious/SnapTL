import { defineStore } from "pinia";
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";

export interface GlossaryEntry {
  id: string;
  source: string;
  target: string;
}

export const useGlossaryStore = defineStore("glossary", () => {
  const entries = ref<GlossaryEntry[]>([]);

  async function load() {
    try {
      const stored = await invoke<GlossaryEntry[] | null>("load_glossary");
      if (stored) entries.value = stored;
    } catch {
      // no stored glossary
    }
  }

  async function save() {
    await invoke("save_glossary", { entries: entries.value });
  }

  async function addEntry(source: string, target: string) {
    entries.value.push({
      id: Date.now().toString(),
      source: source.trim(),
      target: target.trim(),
    });
    await save();
  }

  async function removeEntry(id: string) {
    entries.value = entries.value.filter((e) => e.id !== id);
    await save();
  }

  async function updateEntry(id: string, source: string, target: string) {
    const entry = entries.value.find((e) => e.id === id);
    if (entry) {
      entry.source = source.trim();
      entry.target = target.trim();
      await save();
    }
  }

  function toPromptText(): string {
    if (entries.value.length === 0) return "";
    const lines = entries.value
      .filter((e) => e.source && e.target)
      .map((e) => `${e.source} → ${e.target}`)
      .join("\n");
    if (!lines) return "";
    return `\n\n【固定詞彙表】（翻譯時必須優先採用以下對應，不可更改）：\n${lines}`;
  }

  return { entries, load, addEntry, removeEntry, updateEntry, toPromptText };
});
