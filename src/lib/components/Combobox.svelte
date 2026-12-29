<script lang="ts">
  // Yazarak aranabilen seçim kutusu (Türkçe karakter duyarsız: "kahraman" → Kahramanmaraş,
  // "izmir"/"İZMİR" aynı). Klavye: ↑/↓ gezinme, Enter seçim, Esc kapatma.
  import { ChevronDown, X } from 'lucide-svelte';
  import { foldTr } from '$lib/text';
  import { t } from '$lib/i18n/index.svelte';

  interface Opt {
    value: string;
    label: string;
    hint?: string;
  }
  let {
    options,
    value = $bindable(''),
    placeholder = '',
    id = 'cb-' + Math.random().toString(36).slice(2, 8),
    label = '',
    disabled = false,
    onchange
  }: { options: Opt[]; value?: string; placeholder?: string; id?: string; label?: string; disabled?: boolean; onchange?: (v: string) => void } = $props();

  let open = $state(false);
  let text = $state('');
  let active = $state(0);
  let input = $state<HTMLInputElement | null>(null);
  const current = $derived(options.find((o) => o.value === value));
  const filtered = $derived.by(() => {
    const q = foldTr(text.trim());
    if (!q) return options;
    const starts = options.filter((o) => foldTr(o.label).startsWith(q) || o.value === q);
    const rest = options.filter((o) => !starts.includes(o) && (foldTr(o.label).includes(q) || foldTr(o.hint ?? '').includes(q)));
    return [...starts, ...rest];
  });

  let blurT: ReturnType<typeof setTimeout> | undefined;
  function focused() {
    clearTimeout(blurT);
    open = true;
  }
  // Seçim yapılmadan çıkılırsa yarım kalan arama metni seçili değer gibi görünmesin
  function blurred() {
    blurT = setTimeout(() => {
      open = false;
      text = '';
    }, 150);
  }
  function pick(o: Opt) {
    value = o.value;
    text = '';
    open = false;
    onchange?.(o.value);
  }
  function clear() {
    value = '';
    text = '';
    onchange?.('');
    input?.focus();
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      open = true;
      active = Math.min(active + 1, Math.max(0, filtered.length - 1));
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      active = Math.max(active - 1, 0);
    } else if (e.key === 'Enter') {
      if (open && filtered[active]) {
        e.preventDefault();
        pick(filtered[active]);
      }
    } else if (e.key === 'Escape') {
      open = false;
      text = '';
    }
  }
  $effect(() => {
    void text;
    active = 0;
  });
  $effect(() => {
    if (!open) return;
    document.getElementById(`${id}-opt-${active}`)?.scrollIntoView({ block: 'nearest' });
  });
</script>

<div class="relative">
  <div class="input flex items-center gap-1 !py-0 focus-within:border-accent {disabled ? 'opacity-50' : ''}">
    <input
      bind:this={input}
      {id}
      class="min-w-0 flex-1 bg-transparent py-2.5 outline-none"
      role="combobox"
      aria-expanded={open}
      aria-controls="{id}-list"
      aria-autocomplete="list"
      aria-activedescendant={open && filtered[active] ? `${id}-opt-${active}` : undefined}
      aria-label={label || placeholder}
      autocomplete="off"
      {disabled}
      placeholder={current ? current.label : placeholder}
      class:placeholder-shown-strong={!!current}
      bind:value={text}
      onfocus={focused}
      oninput={() => (open = true)}
      onblur={blurred}
      onkeydown={key}
    />
    {#if value && !disabled}
      <button type="button" class="btn-icon !h-7 !w-7" aria-label={t('common.clear')} title={t('common.clear')} onmousedown={(e) => e.preventDefault()} onclick={clear}><X size={14} /></button>
    {/if}
    <button type="button" class="btn-icon !h-7 !w-7" tabindex="-1" aria-label={label} {disabled} onmousedown={(e) => e.preventDefault()} onclick={() => { const next = !open; input?.focus(); open = next; }}><ChevronDown size={16} /></button>
  </div>
  {#if open && !disabled}
    <ul id="{id}-list" role="listbox" class="card absolute z-30 mt-1 max-h-72 w-full overflow-y-auto py-1 shadow-xl">
      {#each filtered as o, i (o.value)}
        <li
          id="{id}-opt-{i}"
          role="option"
          aria-selected={o.value === value}
          class="flex cursor-pointer items-center justify-between gap-2 px-3 py-2 text-sm {i === active ? 'bg-accent-soft text-accent-text' : ''} {o.value === value ? 'font-semibold' : ''}"
          onmousedown={(e) => { e.preventDefault(); pick(o); }}
          onmouseenter={() => (active = i)}
        >
          <span>{o.label}</span>
          {#if o.hint}<span class="text-xs text-muted">{o.hint}</span>{/if}
        </li>
      {:else}
        <li class="px-3 py-2 text-sm text-muted">{t('common.no_match')}</li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .placeholder-shown-strong::placeholder {
    color: var(--text);
    opacity: 1;
  }
</style>
