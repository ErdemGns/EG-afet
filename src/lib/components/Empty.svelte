<script lang="ts">
  import type { Snippet } from 'svelte';
  // lucide-svelte simgeleri Svelte 4 sınıf bileşenidir; Svelte 5 Component tipine uymadığı için any kullanılır.
  let { icon, title, text = '', children }: { icon?: any; title: string; text?: string; children?: Snippet } = $props();
</script>

<div class="card flex flex-col items-center px-6 py-10 text-center">
  {#if icon}{@const I = icon}<span class="mb-3 rounded-full bg-accent-soft p-3 text-accent-text"><I size={26} /></span>{/if}
  <h2 class="text-base font-semibold">{title}</h2>
  {#if text}<p class="mt-1 max-w-md text-sm text-muted">{text}</p>{/if}
  {#if children}<div class="mt-4 flex flex-wrap justify-center gap-2">{@render children()}</div>{/if}
</div>
