<template><button @click="load">Load</button></template>
<script setup lang="ts">
import { useFetch } from '#app';
const data = useFetch('/api/items');
function load() {
  return data;
}
</script>
