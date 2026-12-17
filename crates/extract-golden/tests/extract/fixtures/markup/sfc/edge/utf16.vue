<template>
  <p title="été 😀">{{ fmt(prix) }} — <Badge /></p>
</template>
<script setup lang="ts">
// café
const prix = calc("€");
function fmt(v: number): string { return `${v} €`; }
</script>
