<script lang="ts">
  // Tek bir görevin ilerlemesi ve denetimleri (duraklat / sürdür / yeniden dene / iptal).
  import { Pause, Play, X, RotateCcw } from 'lucide-svelte';
  import Progress from '$lib/components/Progress.svelte';
  import { taskControl, progressText } from '$lib/stores/packages.svelte';
  import type { TaskInfo } from '$lib/stores/app.svelte';
  import { t, bt } from '$lib/i18n/index.svelte';

  let { task, label = '' }: { task: TaskInfo; label?: string } = $props();
</script>

<div class="flex items-center gap-2">
  <div class="min-w-0 flex-1">
    {#if task.state !== 'error'}
      <Progress value={task.downloaded} max={task.total || 1} indeterminate={!task.total && task.state === 'running'} {label} />
    {/if}
    <div class="mt-1 flex flex-wrap justify-between gap-x-3 text-xs">
      <span class={task.state === 'error' ? 'font-medium text-danger' : 'text-muted'}>
        {t('tasks.state.' + task.state)}{#if task.state !== 'error' && progressText(task)} · {progressText(task)}{/if}
      </span>
      {#if task.message && task.state !== 'error'}<span class="truncate text-muted">{bt(task.message)}</span>{/if}
    </div>
    {#if task.error}<p class="mt-1 text-xs leading-relaxed whitespace-pre-line text-danger">{bt(task.error)}</p>{/if}
  </div>
  {#if task.state === 'running' || task.state === 'queued' || task.state === 'verifying'}
    <button class="btn-icon" title={t('pkg.pause')} aria-label={t('pkg.pause')} onclick={() => taskControl(task.id, 'pause')}><Pause size={16} /></button>
  {:else if task.state !== 'done' && task.state !== 'canceled'}
    <button class="btn btn-sm" onclick={() => taskControl(task.id, 'resume')}>
      {#if task.state === 'error'}<RotateCcw size={15} />{t('pkg.retry')}{:else}<Play size={15} />{t('pkg.resume')}{/if}
    </button>
  {/if}
  {#if task.state !== 'done' && task.state !== 'canceled'}
    <button class="btn-icon" title={t('pkg.cancel')} aria-label={t('pkg.cancel')} onclick={() => taskControl(task.id, 'cancel')}><X size={16} /></button>
  {/if}
</div>
