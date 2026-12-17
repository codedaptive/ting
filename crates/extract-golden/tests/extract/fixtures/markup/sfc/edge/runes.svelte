<script lang="ts">
  let count = $state(0);
  let double = $derived(count * 2);
  $effect(() => log(count));
  function inc(): void { count++; }
</script>

<Button onclick={inc}>{format(double)} {#if ok(count)}<Icon/>{/if}</Button>
<style>
  .a { color: red; } <Fake/> {notACall(1)}
</style>
