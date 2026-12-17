<script context="module">
  preload();
</script>
<script module>
  register();
</script>
<script>
  import { onMount } from 'svelte';
  onMount(() => fetchItems());
</script>
<p>items</p>
