<script lang="ts">
  import type { Snippet } from 'svelte';
  import { Info, TriangleAlert, CircleCheck, CircleX } from 'lucide-svelte';
  let { kind = 'info', children }: { kind?: 'info' | 'warn' | 'ok' | 'error'; children: Snippet } = $props();
  const color = $derived({ info: 'text-accent-text', warn: 'text-warn', ok: 'text-ok', error: 'text-danger' }[kind]);
</script>

<div class="flex items-start gap-3 rounded-[10px] border border-line bg-surface-2/50 px-4 py-3 text-sm" role={kind === 'error' || kind === 'warn' ? 'alert' : 'status'}>
  <span class="mt-0.5 shrink-0 {color}">
    {#if kind === 'warn'}<TriangleAlert size={18} />{:else if kind === 'ok'}<CircleCheck size={18} />{:else if kind === 'error'}<CircleX size={18} />{:else}<Info size={18} />{/if}
  </span>
  <div class="min-w-0 leading-relaxed">{@render children()}</div>
</div>
