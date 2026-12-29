<script lang="ts">
  import type { Snippet } from 'svelte';
  import PrintActions from './PrintActions.svelte';
  let { title, subtitle = '', actions, print = true }: { title: string; subtitle?: string; actions?: Snippet; print?: boolean } = $props();
</script>

<div class="mb-5 flex flex-wrap items-end justify-between gap-3">
  <div class="min-w-0">
    <h1 class="text-2xl font-bold tracking-tight">{title}</h1>
    {#if subtitle}<p class="mt-1 text-sm text-muted">{subtitle}</p>{/if}
  </div>
  {#if actions || print}
    <div class="no-print flex flex-wrap items-center gap-2">
      {#if actions}{@render actions()}{/if}
      {#if print}<PrintActions name={title} />{/if}
    </div>
  {/if}
</div>
