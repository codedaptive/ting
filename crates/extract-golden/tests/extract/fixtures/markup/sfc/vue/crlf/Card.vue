<template>
  <NuxtLink :to="useBar(link.location)">{{ useBar(link) }}</NuxtLink>
  <li v-for="item in items" @click="item.open()">{{ label(item) }}</li>
</template>

<script setup lang="ts">
const { a } = useFoo(1)
const [b] = useFoo(2)
</script>
