<script setup lang="ts">
defineProps<{ src: string }>();
</script>

<template>
  <div class="viewer">
    <img :src="src" alt="Manga page" class="manga-image" />
  </div>
</template>

<style scoped>
.viewer {
  flex: 1;
  overflow: auto;
  display: flex;
  align-items: flex-start;
  justify-content: center;
  padding: 8px;
  background: #111;
}

.manga-image {
  max-width: 100%;
  height: auto;
  object-fit: contain;
  border-radius: 4px;
}
</style>
