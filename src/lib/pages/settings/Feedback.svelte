<script lang="ts">
  import { Mail } from 'lucide-svelte';
  import { openExternal } from '$lib/api';
  import { app } from '$lib/stores/app.svelte';
  import { t } from '$lib/i18n/index.svelte';

  let kind = $state('bug');
  let text = $state('');
  function send() {
    const subject = encodeURIComponent(`EG AFET ${app.info?.version ?? ''} – ${t('feedback.kinds.' + kind)}`);
    const body = encodeURIComponent(`${text}\n\n---\n${app.info?.os ?? ''} ${app.info?.arch ?? ''} · v${app.info?.version ?? ''}`);
    openExternal(`mailto:ersin.gunes@muhendis.me?subject=${subject}&body=${body}`);
  }
</script>

<h2 class="text-xl font-bold">{t('feedback.title')}</h2>
<p class="mt-1 mb-5 text-sm text-muted">{t('feedback.subtitle')}</p>
<div class="card space-y-4 px-5 py-5">
  <div>
    <label class="label" for="fb-kind">{t('feedback.kind')}</label>
    <select id="fb-kind" class="input max-w-xs" bind:value={kind}>
      <option value="bug">{t('feedback.kinds.bug')}</option>
      <option value="idea">{t('feedback.kinds.idea')}</option>
      <option value="data">{t('feedback.kinds.data')}</option>
    </select>
  </div>
  <div>
    <label class="label" for="fb-text">{t('feedback.message')}</label>
    <textarea id="fb-text" class="input min-h-[9rem]" bind:value={text} placeholder={t('feedback.placeholder')}></textarea>
  </div>
  <p class="text-xs text-muted">{t('feedback.privacy')}</p>
  <div class="flex flex-wrap gap-2">
    <button class="btn btn-primary" onclick={send} disabled={!text.trim()}><Mail size={16} />{t('feedback.send_mail')}</button>
  </div>
</div>
