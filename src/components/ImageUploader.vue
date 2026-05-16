<script setup lang="ts">
import { ref } from "vue";
import { NUpload, NUploadDragger, NText, NP, useMessage } from "naive-ui";
import type { UploadFileInfo } from "naive-ui";
import { useOcrStore } from "../stores/ocr";

const ocr = useOcrStore();
const message = useMessage();
const uploading = ref(false);

async function handleChange(options: { fileList: UploadFileInfo[] }) {
  const file = options.fileList[0]?.file;
  if (!file) return;

  const allowedTypes = ["image/jpeg", "image/png", "image/webp", "image/gif"];
  if (!allowedTypes.includes(file.type)) {
    message.warning("請上傳 JPEG、PNG、WebP 或 GIF 格式的圖片");
    return;
  }

  uploading.value = true;
  try {
    const dataUrl = await readFileAsDataUrl(file);
    const base64 = dataUrl.split(",")[1];
    await ocr.processImage(base64, file.type, dataUrl);
  } catch (e) {
    message.error(`處理失敗：${e}`);
  } finally {
    uploading.value = false;
  }
}

function readFileAsDataUrl(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = (e) => resolve(e.target?.result as string);
    reader.onerror = reject;
    reader.readAsDataURL(file);
  });
}
</script>

<template>
  <div class="uploader-wrapper">
    <NUpload
      :max="1"
      :show-file-list="false"
      accept="image/jpeg,image/png,image/webp,image/gif"
      @change="handleChange"
    >
      <NUploadDragger>
        <div class="upload-content">
          <NText style="font-size: 1.5rem">📁</NText>
          <NP>拖放或點擊上傳漫畫圖片</NP>
          <NText depth="3" style="font-size: 0.8rem">支援 JPEG、PNG、WebP</NText>
        </div>
      </NUploadDragger>
    </NUpload>
  </div>
</template>

<style scoped>
.uploader-wrapper {
  padding: 12px;
  flex-shrink: 0;
}

.upload-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 8px 0;
}
</style>
