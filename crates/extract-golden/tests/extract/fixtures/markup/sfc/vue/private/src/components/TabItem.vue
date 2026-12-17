<script lang="ts" setup>
import { computed } from "vue";
const isActive = computed(() => true);
</script>

<template><div v-if="isActive" /></template>
