<template>
  <p>{{ formatPrice(item.price) }}</p>
  <button @click="save(item)">save</button>
</template>

<script setup lang="ts">
import { formatPrice } from '../utils/format';
const props = defineProps<{ item: { price: number } }>();
function save(item: unknown) { return item; }
</script>
