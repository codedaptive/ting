<template>
  <p :title="fullName" @click="reset(form)">{{ title() }}</p>
</template>
<script>
export default {
  computed: {
    title() { return this.first },
    fullName: {
      get() { return join(this.first, this.last) },
      set(v) { split(v) }
    }
  },
  watch: {
    'form.email'(value) { check(value) },
    loading: 'onLoading'
  },
  mounted: function () { focus() },
  methods: {
    reset: (form) => clear(form)
  }
}
</script>
