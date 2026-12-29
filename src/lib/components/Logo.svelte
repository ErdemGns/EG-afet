<script lang="ts">
  let { size = 28, title = 'EG AFET' }: { size?: number; title?: string } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 512 512" role="img" aria-label={title}>
  <rect width="512" height="512" rx="112" fill="#0F1A2E" />
  <path d="M256 50 L424 110 V250 C424 352 352 428 256 462 C160 428 88 352 88 250 V110 Z" fill="#15233A" stroke="#E8901C" stroke-width="20" stroke-linejoin="round" />
  <path d="M168 250 L256 172 L344 250" fill="none" stroke="#F5F7FA" stroke-width="22" stroke-linecap="round" stroke-linejoin="round" />
  <path d="M194 236 V316 H318 V236" fill="none" stroke="#F5F7FA" stroke-width="22" stroke-linecap="round" stroke-linejoin="round" />
  <rect x="240" y="268" width="32" height="48" rx="4" fill="#E8901C" />
  <polyline points="132,362 196,362 218,330 244,398 270,342 290,362 380,362" fill="none" stroke="#E8901C" stroke-width="18" stroke-linecap="round" stroke-linejoin="round" />
</svg>
