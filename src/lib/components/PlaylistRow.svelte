<script lang="ts">
  import type { Playlist } from "$lib/api";
  import { i18n } from "$lib/i18n.svelte";

  let {
    playlist,
    selected,
    index,
    mine,
    ontoggle,
    onhover,
  }: {
    playlist: Playlist;
    selected: boolean;
    index: number;
    mine: boolean;
    ontoggle: (e: MouseEvent) => void;
    onhover: (url: string | null) => void;
  } = $props();

  let loaded = $state(false);
</script>

<button
  class="row"
  class:selected
  style="--d:{Math.min(index, 30) * 16}ms"
  onclick={ontoggle}
  onmouseenter={() => onhover(playlist.thumb)}
  onmouseleave={() => onhover(null)}
  aria-pressed={selected}
  title={playlist.name}
>
  <span class="check" aria-hidden="true">
    <svg viewBox="0 0 24 24" width="12" height="12"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>
  </span>

  <div class="thumb">
    {#if playlist.thumb}
      <img src={playlist.thumb} alt="" loading="lazy" draggable="false" class:loaded onload={() => (loaded = true)} />
    {:else}
      <svg width="16" height="16" viewBox="0 0 24 24" aria-hidden="true"
        ><path d="M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0Zm11-2a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z" stroke="currentColor" stroke-width="1.8" fill="none" stroke-linejoin="round" /></svg
      >
    {/if}
  </div>

  <div class="text">
    <div class="name">{playlist.name || "—"}</div>
    {#if !playlist.owned}<div class="owner">{i18n.t.by} {playlist.ownerName}</div>{/if}
  </div>

  {#if mine && playlist.public != null}
    <span class="vis" class:priv={!playlist.public}>
      {#if playlist.public}
        <svg width="11" height="11" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2.4" fill="none" /><path d="M3 12h18M12 3c2.5 2.6 3.8 5.6 3.8 9s-1.3 6.4-3.8 9c-2.5-2.6-3.8-5.6-3.8-9S9.5 5.6 12 3" stroke="currentColor" stroke-width="2" fill="none" /></svg>
        {i18n.t.public}
      {:else}
        <svg width="11" height="11" viewBox="0 0 24 24"><path d="M7 10V7a5 5 0 0 1 10 0v3M5 10h14v11H5z" stroke="currentColor" stroke-width="2.4" fill="none" /></svg>
        {i18n.t.private}
      {/if}
    </span>
  {/if}

  <span class="tracks">{playlist.tracks != null ? i18n.t.tracks(playlist.tracks) : "—"}</span>
</button>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    height: 54px;
    padding: 0 14px 0 12px;
    border-radius: 11px;
    text-align: left;
    border: 1px solid transparent;
    transition:
      background 0.2s,
      border-color 0.2s,
      transform 0.4s var(--spring);
    animation: slide 0.45s var(--ease-out) backwards;
    animation-delay: var(--d);
  }
  .row:nth-child(even) {
    background: rgba(255, 255, 255, 0.018);
  }
  .row:hover {
    background: var(--surface-2);
  }
  .row:active {
    transform: scale(0.99);
    transition-duration: 0.1s;
  }
  .row.selected {
    background: rgba(62, 224, 143, 0.09);
    border-color: rgba(62, 224, 143, 0.28);
  }
  .check {
    flex: none;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    border: 1.5px solid rgba(255, 255, 255, 0.28);
    transition:
      background 0.2s,
      border-color 0.2s,
      transform 0.4s var(--spring);
  }
  .row:hover .check {
    border-color: rgba(255, 255, 255, 0.55);
  }
  .selected .check {
    background: var(--accent);
    border-color: var(--accent);
    transform: scale(1.08);
    box-shadow: 0 2px 10px rgba(62, 224, 143, 0.45);
  }
  .check path {
    fill: none;
    stroke: var(--accent-ink);
    stroke-width: 3.2;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-dasharray: 22;
    stroke-dashoffset: 22;
    transition: stroke-dashoffset 0.3s var(--ease-out);
  }
  .selected .check path {
    stroke-dashoffset: 0;
  }
  .thumb {
    flex: none;
    width: 38px;
    height: 38px;
    border-radius: 7px;
    overflow: hidden;
    display: grid;
    place-items: center;
    color: var(--faint);
    background: linear-gradient(135deg, #1b1b22, #121217);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.35);
  }
  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0;
    transition: opacity 0.4s;
  }
  .thumb img.loaded {
    opacity: 1;
  }
  .text {
    flex: 1;
    min-width: 0;
  }
  .name,
  .owner {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .name {
    font-weight: 500;
  }
  .owner {
    font-size: 12px;
    color: var(--muted);
  }
  .vis {
    flex: none;
    width: 92px;
    justify-content: center;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11.5px;
    font-weight: 500;
    padding: 3px 9px;
    border-radius: 99px;
    color: var(--accent-2);
    background: rgba(43, 210, 255, 0.1);
  }
  .vis.priv {
    color: var(--muted);
    background: rgba(255, 255, 255, 0.06);
  }
  .tracks {
    flex: none;
    width: 96px;
    text-align: right;
    color: var(--muted);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
  }
  @keyframes slide {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
</style>
