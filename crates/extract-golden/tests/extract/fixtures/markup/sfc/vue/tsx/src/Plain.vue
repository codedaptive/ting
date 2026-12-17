<template><p>{{ n }}</p></template>
<script setup lang="ts">
interface Count { n: number }
const count: Count = { n: 1 };
const n = count.n;
</script>
