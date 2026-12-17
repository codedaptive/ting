<template>
  <p>{{ total(items) }}</p>
  <button @click="submit(form)">send</button>
</template>

<script>
export default {
  methods: {
    total(items) { return items.length },
    submit(form) { return form }
  }
}
</script>
