<template>
  <form>
    <button @click="handleLogin">Sign in</button>
  </form>
</template>

<script>
export default {
  name: 'Login',
  data() {
    return { loading: false }
  },
  methods: {
    handleLogin() {
      if (this.validate()) {
        this.loading = true
      }
    },
    validate() {
      return true
    }
  }
}
</script>
