<script lang="ts">
  let { size = 56 }: { size?: number } = $props();
</script>

<!-- Two stacked "covers" with a download arrow. -->
<svg width={size} height={size} viewBox="0 0 64 64" aria-hidden="true">
  <defs>
    <linearGradient id="lg-a" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#3ee08f" />
      <stop offset="1" stop-color="#2bd2ff" />
    </linearGradient>
    <linearGradient id="lg-b" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#ffffff" stop-opacity=".22" />
      <stop offset="1" stop-color="#ffffff" stop-opacity=".06" />
    </linearGradient>
  </defs>
  <rect x="14" y="6" width="42" height="42" rx="11" fill="url(#lg-b)" stroke="rgba(255,255,255,.18)" />
  <rect x="8" y="14" width="42" height="42" rx="11" fill="url(#lg-a)" />
  <path d="M29 25v16m0 0-6.5-6.5M29 41l6.5-6.5" stroke="#04140c" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" fill="none" />
  <path d="M20 46h18" stroke="#04140c" stroke-width="4" stroke-linecap="round" />
</svg>
