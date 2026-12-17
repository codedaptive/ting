<template>
  <button @click="close">x</button>
  <button @click="emit('cancel')">cancel</button>
  <button @click="open = !open">toggle</button>
</template>

<script setup lang="ts">
const emit = defineEmits(['cancel']);
let open = false;
function close() { open = false; }
</script>
