<script setup lang="ts">
import { NSelect } from "naive-ui";
import { useOcrStore } from "../stores/ocr";

const ocr = useOcrStore();

const options = [
  { label: "繁體中文", value: "繁體中文" },
  { label: "簡體中文", value: "簡體中文" },
  { label: "英文", value: "English" },
  { label: "日文", value: "日本語" },
  { label: "韓文", value: "한국어" },
];
</script>

<template>
  <NSelect v-model:value="ocr.targetLang" :options="options" style="width: 140px" size="small" />
</template>
