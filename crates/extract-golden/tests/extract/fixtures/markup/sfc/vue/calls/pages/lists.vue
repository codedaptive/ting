<template>
  <button @click="clearError(true)">x</button>
</template>

<script setup lang="ts">
function clearError(focus: boolean) { return focus; }
onDeactivated(() => clearError(false));
</script>
