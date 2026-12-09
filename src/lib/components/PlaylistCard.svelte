<script lang="ts">
  import type { Playlist } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";

  let {
    playlist,
    selected,
    index,
    ontoggle,
    onhover,
  }: {
    playlist: Playlist;
    selected: boolean;
    index: number;
    ontoggle: (e: MouseEvent) => void;
    onhover: (url: string | null) => void;
  } = $props();

  let loaded = $state(false);
</script>

<button
  class="card"
  class:selected
  style="--d:{Math.min(index, 24) * 28}ms"
  onclick={ontoggle}
  onmouseenter={() => onhover(playlist.thumb)}
  onmouseleave={() => onhover(null)}
  aria-pressed={selected}
  title={playlist.name}
>
  <div class="cover">
    {#if playlist.thumb}
      <img src={playlist.thumb} alt="" loading="lazy" draggable="false" class:loaded onload={() => (loaded = true)} />
    {:else}
      <div class="placeholder">
        <svg width="34" height="34" viewBox="0 0 24 24" aria-hidden="true"
          ><path d="M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0Zm11-2a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z" stroke="currentColor" stroke-width="1.6" fill="none" stroke-linejoin="round" /></svg
        >
        <span>{i18n.t.noCover}</span>
      </div>
    {/if}
    <div class="shine"></div>
    <div class="badges">
      {#if playlist.public === false}<span class="badge" title={i18n.t.private}
          ><svg width="11" height="11" viewBox="0 0 24 24"><path d="M7 10V7a5 5 0 0 1 10 0v3M5 10h14v11H5z" stroke="currentColor" stroke-width="2.4" fill="none" /></svg></span
        >{/if}
      {#if playlist.collaborative}<span class="badge" title={i18n.t.collab}
          ><svg width="12" height="12" viewBox="0 0 24 24"><path d="M16 19v-1a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v1M9 10a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7m13 9v-1a4 4 0 0 0-3-3.9M16 3.1a3.5 3.5 0 0 1 0 6.8" stroke="currentColor" stroke-width="2.2" fill="none" stroke-linecap="round" /></svg></span
        >{/if}
    </div>
    <span class="check" aria-hidden="true">
      <svg viewBox="0 0 24 24" width="14" height="14"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>
    </span>
  </div>
  <div class="meta">
    <div class="name">{playlist.name || "—"}</div>
    <div class="sub">
      {#if !playlist.owned}{i18n.t.by} {playlist.ownerName}{#if playlist.tracks != null} · {/if}{/if}{#if playlist.tracks != null}{i18n.t.tracks(playlist.tracks)}{/if}
    </div>
  </div>
</button>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px;
    border-radius: 16px;
    text-align: left;
    background: transparent;
    border: 1px solid transparent;
    transition:
      background 0.25s,
      border-color 0.25s,
      transform 0.45s var(--spring);
    /* `backwards` (not `both`) so the hover transform still works afterwards */
    animation: rise 0.6s var(--ease-out) backwards;
    animation-delay: var(--d);
    min-width: 0;
  }
  .card:hover {
    background: var(--surface);
    border-color: var(--border);
    transform: translateY(-3px);
  }
  .card:active {
    transform: scale(0.97);
    transition-duration: 0.12s;
  }
  .cover {
    position: relative;
    aspect-ratio: 1;
    border-radius: 11px;
    overflow: hidden;
    background: linear-gradient(135deg, #1b1b22, #121217);
    box-shadow:
      0 1px 0 rgba(255, 255, 255, 0.06) inset,
      0 10px 28px rgba(0, 0, 0, 0.45);
    transition:
      transform 0.5s var(--spring),
      box-shadow 0.3s;
  }
  .card:hover .cover {
    box-shadow:
      0 1px 0 rgba(255, 255, 255, 0.08) inset,
      0 18px 40px rgba(0, 0, 0, 0.55);
  }
  .selected .cover {
    transform: scale(0.93);
    box-shadow:
      0 0 0 3px var(--accent),
      0 0 0 7px rgba(62, 224, 143, 0.18),
      0 14px 34px rgba(0, 0, 0, 0.5);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    opacity: 0;
    transform: scale(1.08);
    filter: blur(10px);
    transition:
      opacity 0.6s var(--ease-out),
      transform 0.9s var(--ease-out),
      filter 0.6s var(--ease-out);
  }
  img.loaded {
    opacity: 1;
    transform: scale(1);
    filter: none;
  }
  .card:hover img.loaded {
    transform: scale(1.045);
  }
  .placeholder {
    position: absolute;
    inset: 0;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 8px;
    color: var(--faint);
    font-size: 12px;
  }
  .shine {
    position: absolute;
    inset: 0;
    background: linear-gradient(115deg, transparent 35%, rgba(255, 255, 255, 0.14) 50%, transparent 65%);
    transform: translateX(-100%);
    pointer-events: none;
  }
  .card:hover .shine {
    transform: translateX(100%);
    transition: transform 0.9s var(--ease-out);
  }
  .badges {
    position: absolute;
    left: 8px;
    bottom: 8px;
    display: flex;
    gap: 5px;
  }
  .badge {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 7px;
    color: #fff;
    background: rgba(0, 0, 0, 0.55);
    backdrop-filter: blur(10px);
  }
  .check {
    position: absolute;
    top: 8px;
    right: 8px;
    width: 24px;
    height: 24px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    background: rgba(0, 0, 0, 0.45);
    border: 1.5px solid rgba(255, 255, 255, 0.75);
    backdrop-filter: blur(10px);
    opacity: 0;
    transform: scale(0.6);
    transition:
      opacity 0.2s,
      transform 0.45s var(--spring),
      background 0.2s,
      border-color 0.2s;
  }
  .card:hover .check {
    opacity: 1;
    transform: scale(1);
  }
  .selected .check {
    opacity: 1;
    transform: scale(1);
    background: var(--accent);
    border-color: var(--accent);
    box-shadow: 0 4px 12px rgba(62, 224, 143, 0.5);
  }
  .check path {
    fill: none;
    stroke: var(--accent-ink);
    stroke-width: 3;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-dasharray: 22;
    stroke-dashoffset: 22;
    transition: stroke-dashoffset 0.35s var(--ease-out) 0.05s;
  }
  .selected .check path {
    stroke-dashoffset: 0;
  }
  .meta {
    min-width: 0;
    padding: 0 2px;
  }
  .name {
    font-weight: 600;
    font-size: 13.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .sub {
    color: var(--muted);
    font-size: 12px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-height: 17px;
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(18px) scale(0.96);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
</style>
