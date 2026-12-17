<script setup lang="ts">
export interface TableConfig {
  hideColumns: boolean;
}
defineProps<{ config: TableConfig }>();
</script>

<template><table /></template>
