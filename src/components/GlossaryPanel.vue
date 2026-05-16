<script setup lang="ts">
import { ref } from "vue";
import {
  NModal, NButton, NInput, NSpace, NDataTable, NText,
  NPopconfirm, NTag, useMessage, type DataTableColumns,
} from "naive-ui";
import { useGlossaryStore, type GlossaryEntry } from "../stores/glossary";

const glossary = useGlossaryStore();
const message = useMessage();
const showModal = ref(false);

const newSource = ref("");
const newTarget = ref("");
const editingId = ref<string | null>(null);
const editSource = ref("");
const editTarget = ref("");

async function handleAdd() {
  if (!newSource.value.trim() || !newTarget.value.trim()) {
    message.warning("原文與譯文皆不可為空");
    return;
  }
  await glossary.addEntry(newSource.value, newTarget.value);
  newSource.value = "";
  newTarget.value = "";
  message.success("已新增詞條");
}

function startEdit(entry: GlossaryEntry) {
  editingId.value = entry.id;
  editSource.value = entry.source;
  editTarget.value = entry.target;
}

async function confirmEdit() {
  if (!editingId.value) return;
  await glossary.updateEntry(editingId.value, editSource.value, editTarget.value);
  editingId.value = null;
  message.success("已更新");
}

async function handleDelete(id: string) {
  await glossary.removeEntry(id);
  message.success("已刪除");
}

const columns: DataTableColumns<GlossaryEntry> = [
  {
    title: "原文",
    key: "source",
    render: (row) => {
      if (editingId.value === row.id) {
        return h(NInput, {
          value: editSource.value,
          size: "small",
          onUpdateValue: (v: string) => { editSource.value = v; },
        });
      }
      return h(NTag, { type: "info", size: "small" }, { default: () => row.source });
    },
  },
  {
    title: "→ 譯文",
    key: "target",
    render: (row) => {
      if (editingId.value === row.id) {
        return h(NInput, {
          value: editTarget.value,
          size: "small",
          onUpdateValue: (v: string) => { editTarget.value = v; },
        });
      }
      return h(NTag, { type: "success", size: "small" }, { default: () => row.target });
    },
  },
  {
    title: "",
    key: "actions",
    width: 120,
    render: (row) => {
      if (editingId.value === row.id) {
        return h(NSpace, { size: "small" }, {
          default: () => [
            h(NButton, { size: "tiny", type: "primary", onClick: confirmEdit }, { default: () => "✓" }),
            h(NButton, { size: "tiny", onClick: () => { editingId.value = null; } }, { default: () => "✕" }),
          ],
        });
      }
      return h(NSpace, { size: "small" }, {
        default: () => [
          h(NButton, { size: "tiny", quaternary: true, onClick: () => startEdit(row) }, { default: () => "編輯" }),
          h(NPopconfirm, { onPositiveClick: () => handleDelete(row.id) }, {
            trigger: () => h(NButton, { size: "tiny", quaternary: true, type: "error" }, { default: () => "刪除" }),
            default: () => "確認刪除此詞條？",
          }),
        ],
      });
    },
  },
];

// Need to import h for render functions
import { h } from "vue";
</script>

<template>
  <NButton size="small" quaternary @click="showModal = true">
    詞彙表
    <NTag
      v-if="glossary.entries.length"
      size="tiny"
      type="info"
      style="margin-left: 4px"
    >
      {{ glossary.entries.length }}
    </NTag>
  </NButton>

  <NModal v-model:show="showModal" preset="card" style="width: 620px" title="自訂詞彙表">
    <NSpace vertical size="large">
      <NText depth="2" style="font-size: 0.85rem">
        翻譯時模型將優先使用此表的對應詞彙，適合固定人名、地名、技能名等。
      </NText>

      <!-- 新增列 -->
      <NSpace align="center">
        <NInput
          v-model:value="newSource"
          placeholder="原文（例：炭治郎）"
          style="width: 180px"
          size="small"
          @keyup.enter="handleAdd"
        />
        <NText depth="3">→</NText>
        <NInput
          v-model:value="newTarget"
          placeholder="譯文（例：Tanjiro）"
          style="width: 180px"
          size="small"
          @keyup.enter="handleAdd"
        />
        <NButton type="primary" size="small" @click="handleAdd">新增</NButton>
      </NSpace>

      <!-- 詞條列表 -->
      <NDataTable
        v-if="glossary.entries.length"
        :columns="columns"
        :data="glossary.entries"
        :pagination="false"
        size="small"
        max-height="320"
      />
      <NText v-else depth="3" style="font-size: 0.85rem; text-align: center; display: block; padding: 20px 0">
        尚無詞條，新增後翻譯時將自動套用。
      </NText>
    </NSpace>
  </NModal>
</template>
