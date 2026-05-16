<script setup lang="ts">
import { NInput, NButton, NSpin, NAlert, NDivider, NSpace, NText } from "naive-ui";
import LanguageSelector from "./LanguageSelector.vue";
import { useOcrStore } from "../stores/ocr";

const ocr = useOcrStore();
</script>

<template>
  <div class="text-panel">
    <NSpin :show="ocr.isLoading" class="spin-wrap">
      <div class="panel-inner">
        <NAlert v-if="ocr.error" type="error" style="margin-bottom: 12px">
          {{ ocr.error }}
        </NAlert>

        <div class="section">
          <NText strong class="label">原文</NText>
          <NInput
            v-model:value="ocr.originalText"
            type="textarea"
            placeholder="OCR 辨識結果將顯示於此…"
            :autosize="{ minRows: 6, maxRows: 14 }"
          />
        </div>

        <NDivider />

        <div class="section">
          <div class="section-header">
            <NSpace align="center">
              <NText strong class="label">譯文</NText>
              <NText v-if="ocr.modelUsed" depth="3" style="font-size: 0.75rem">
                {{ ocr.modelUsed }}
              </NText>
            </NSpace>
            <NSpace>
              <LanguageSelector />
              <NButton
                type="primary"
                size="small"
                :loading="ocr.isLoading"
                :disabled="!ocr.imageBase64"
                @click="ocr.translateOnly()"
              >
                重新翻譯
              </NButton>
            </NSpace>
          </div>
          <NInput
            :value="ocr.translatedText"
            type="textarea"
            placeholder="翻譯結果將顯示於此…"
            :autosize="{ minRows: 6, maxRows: 14 }"
            readonly
          />
        </div>
      </div>
    </NSpin>
  </div>
</template>

<style scoped>
.text-panel {
  height: 100%;
  overflow: auto;
  padding: 16px;
}

.spin-wrap {
  height: 100%;
}

.panel-inner {
  display: flex;
  flex-direction: column;
  gap: 12px;
  height: 100%;
}

.section {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.section-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.label {
  font-size: 0.85rem;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  color: #e94560;
}
</style>
