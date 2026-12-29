<script lang="ts">
  import { X, CircleCheck, CircleX, Info, TriangleAlert } from 'lucide-svelte';
  import { toasts, dismiss } from '$lib/stores/toast.svelte';
  import { t } from '$lib/i18n/index.svelte';
  const color = { ok: 'text-ok', error: 'text-danger', info: 'text-accent-text', warn: 'text-warn' } as const;
</script>

<div class="no-print pointer-events-none fixed right-4 bottom-4 z-[100] flex w-[min(28rem,calc(100vw-2rem))] flex-col gap-2" aria-live="polite">
  {#each toasts as tt (tt.id)}
    <div class="card pointer-events-auto flex items-start gap-3 px-4 py-3 text-sm shadow-xl" role={tt.kind === 'error' ? 'alert' : 'status'}>
      <span class="mt-0.5 shrink-0 {color[tt.kind]}">
        {#if tt.kind === 'ok'}<CircleCheck size={18} />{:else if tt.kind === 'error'}<CircleX size={18} />{:else if tt.kind === 'warn'}<TriangleAlert size={18} />{:else}<Info size={18} />{/if}
      </span>
      <div class="min-w-0 flex-1">
        <p class="leading-relaxed whitespace-pre-line">{tt.text}</p>
        {#if tt.action}
          <button
            class="btn btn-sm mt-2"
            onclick={() => {
              tt.action?.run();
              dismiss(tt.id);
            }}>{tt.action.label}</button
          >
        {/if}
      </div>
      <button class="btn-icon -my-1 -mr-2" aria-label={t('common.close')} title={t('common.close')} onclick={() => dismiss(tt.id)}><X size={16} /></button>
    </div>
  {/each}
</div>
