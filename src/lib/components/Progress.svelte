<script lang="ts">
  let { value = 0, max = 100, label = '', indeterminate = false }: { value?: number; max?: number; label?: string; indeterminate?: boolean } = $props();
  const pct = $derived(max > 0 ? Math.min(100, Math.max(0, (value / max) * 100)) : 0);
</script>

<div
  class="h-2 w-full overflow-hidden rounded-full bg-surface-2"
  role="progressbar"
  aria-label={label}
  aria-valuemin={0}
  aria-valuemax={100}
  aria-valuenow={indeterminate ? undefined : Math.round(pct)}
>
  {#if indeterminate}
    <div class="h-full w-1/3 animate-pulse rounded-full bg-accent"></div>
  {:else}
    <div class="h-full rounded-full bg-accent transition-[width] duration-300" style="width:{pct}%"></div>
  {/if}
</div>
