<script setup lang="ts">
import { onMounted } from "vue";
import { NConfigProvider, NMessageProvider, darkTheme, NGlobalStyle } from "naive-ui";
import LoginButton from "./components/LoginButton.vue";
import GlossaryPanel from "./components/GlossaryPanel.vue";
import ImageUploader from "./components/ImageUploader.vue";
import MangaViewer from "./components/MangaViewer.vue";
import TextPanel from "./components/TextPanel.vue";
import { useAuthStore } from "./stores/auth";
import { useOcrStore } from "./stores/ocr";
import { useGlossaryStore } from "./stores/glossary";

const auth = useAuthStore();
const ocr = useOcrStore();
const glossary = useGlossaryStore();

onMounted(async () => {
  await auth.loadFromStore();
  await glossary.load();
});
</script>

<template>
  <NConfigProvider :theme="darkTheme">
    <NGlobalStyle />
    <NMessageProvider>
      <div class="app-layout">
        <header class="app-header">
          <span class="app-title">MangaLens</span>
          <div class="header-actions">
            <GlossaryPanel v-if="auth.isLoggedIn" />
            <LoginButton />
          </div>
        </header>

        <main class="app-body">
          <div v-if="!auth.isLoggedIn" class="splash">
            <p>請先設定 Gemini API Key 以使用 OCR 翻譯功能。</p>
            <LoginButton />
          </div>

          <template v-else>
            <div class="left-pane">
              <ImageUploader />
              <MangaViewer v-if="ocr.imageSrc" :src="ocr.imageSrc" />
            </div>
            <div class="right-pane">
              <TextPanel />
            </div>
          </template>
        </main>
      </div>
    </NMessageProvider>
  </NConfigProvider>
</template>

<style>
* {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
}

body {
  font-family: "Segoe UI", system-ui, sans-serif;
  background: #1a1a2e;
  color: #e0e0e0;
  height: 100vh;
  overflow: hidden;
}

.app-layout {
  display: flex;
  flex-direction: column;
  height: 100vh;
}

.app-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 20px;
  background: #16213e;
  border-bottom: 1px solid #0f3460;
  flex-shrink: 0;
}

.app-title {
  font-size: 1.3rem;
  font-weight: 700;
  letter-spacing: 1px;
  color: #e94560;
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.app-body {
  display: flex;
  flex: 1;
  overflow: hidden;
}

.splash {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 20px;
  color: #aaa;
}

.left-pane {
  flex: 1;
  display: flex;
  flex-direction: column;
  border-right: 1px solid #0f3460;
  overflow: hidden;
}

.right-pane {
  flex: 1;
  overflow: hidden;
}
</style>
