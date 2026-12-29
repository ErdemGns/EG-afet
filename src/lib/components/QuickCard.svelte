<script lang="ts">
  import type { Snippet } from 'svelte';
  let { icon, title, text, onclick, children, accent = false }: { icon: any; title: string; text?: string; onclick?: () => void; children?: Snippet; accent?: boolean } = $props();
  const I = $derived(icon);
</script>

<button type="button" {onclick} class="card flex h-full flex-col items-start gap-2 px-5 py-4 text-left transition-colors hover:border-accent {accent ? 'border-accent/60 bg-accent-soft' : ''}">
  <span class="rounded-[9px] bg-accent-soft p-2 text-accent-text"><I size={20} aria-hidden="true" /></span>
  <span class="text-sm font-semibold">{title}</span>
  {#if text}<span class="text-xs leading-relaxed text-muted">{text}</span>{/if}
  {#if children}<div class="w-full text-sm">{@render children()}</div>{/if}
</button>
