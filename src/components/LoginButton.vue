<script setup lang="ts">
import { ref } from "vue";
import { NButton, NSpace, NInput, NModal, NCard, NText, useMessage } from "naive-ui";
import { useAuthStore } from "../stores/auth";

const auth = useAuthStore();
const message = useMessage();
const showModal = ref(false);
const inputKey = ref("");
const saving = ref(false);

async function handleSave() {
  const key = inputKey.value.trim();
  if (!key.startsWith("AIza")) {
    message.warning("API Key 格式不正確，應以 AIza 開頭");
    return;
  }
  saving.value = true;
  try {
    await auth.setApiKey(key);
    message.success("API Key 已儲存");
    showModal.value = false;
    inputKey.value = "";
  } catch (e) {
    message.error(`儲存失敗：${e}`);
  } finally {
    saving.value = false;
  }
}

async function handleClear() {
  await auth.logout();
  message.info("API Key 已清除");
}

function openModal() {
  inputKey.value = "";
  showModal.value = true;
}
</script>

<template>
  <NSpace v-if="auth.isLoggedIn" align="center">
    <NText depth="3" style="font-size: 0.8rem">API Key ✓</NText>
    <NButton size="small" quaternary @click="handleClear">清除</NButton>
  </NSpace>

  <NButton v-else type="primary" size="small" @click="openModal">
    設定 API Key
  </NButton>

  <NModal v-model:show="showModal" preset="card" style="width: 480px" title="設定 Gemini API Key">
    <NCard :bordered="false" size="small">
      <NSpace vertical size="large">
        <NText depth="2" style="font-size: 0.9rem">
          請前往 <a href="https://aistudio.google.com/app/apikey" target="_blank" style="color: #e94560">Google AI Studio</a> 取得免費 API Key，貼入下方。
        </NText>
        <NInput
          v-model:value="inputKey"
          placeholder="AIzaSy..."
          type="password"
          show-password-on="click"
          @keyup.enter="handleSave"
        />
        <NSpace justify="end">
          <NButton @click="showModal = false">取消</NButton>
          <NButton type="primary" :loading="saving" @click="handleSave">儲存</NButton>
        </NSpace>
      </NSpace>
    </NCard>
  </NModal>
</template>
