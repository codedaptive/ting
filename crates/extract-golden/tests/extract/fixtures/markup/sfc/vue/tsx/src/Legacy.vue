<template><p>{{ total }}</p></template>
<script>
export default { computed: { total() { return sum(1, 2); } } };
function sum(a, b) { return a + b; }
</script>
