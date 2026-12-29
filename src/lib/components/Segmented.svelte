<script lang="ts" generics="T extends string">
  interface Opt { value: T; label: string; icon?: any }
  let { options, value = $bindable(), label, onchange, size = 'md' }: { options: Opt[]; value: T; label: string; onchange?: (v: T) => void; size?: 'sm' | 'md' } = $props();
  function pick(v: T) {
    value = v;
    onchange?.(v);
  }
  function key(e: KeyboardEvent, i: number) {
    const d = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
    if (!d) return;
    e.preventDefault();
    const n = (i + d + options.length) % options.length;
    pick(options[n].value);
    ((e.currentTarget as HTMLElement).parentElement?.children[n] as HTMLElement)?.focus();
  }
</script>

<div role="radiogroup" aria-label={label} class="inline-flex flex-wrap gap-1 rounded-[10px] border border-line bg-surface-2/60 p-1">
  {#each options as o, i (o.value)}
    {@const on = o.value === value}
    <button
      type="button"
      role="radio"
      aria-checked={on}
      tabindex={on ? 0 : -1}
      onclick={() => pick(o.value)}
      onkeydown={(e) => key(e, i)}
      class="inline-flex items-center gap-1.5 rounded-[7px] border font-medium transition-colors {size === 'sm' ? 'px-2.5 py-1 text-xs' : 'px-3 py-1.5 text-sm'} {on
        ? 'border-accent bg-accent-soft text-accent-text'
        : 'border-transparent text-muted hover:text-fg'}"
    >
      {#if o.icon}<o.icon size={15} aria-hidden="true" />{/if}
      <span>{o.label}</span>
    </button>
  {/each}
</div>
