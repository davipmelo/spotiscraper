<script lang="ts">
  import { fade, scale } from "svelte/transition";
  import { backOut, cubicOut } from "svelte/easing";
  import Spinner from "./Spinner.svelte";
  import { i18n } from "$lib/i18n.svelte";
  import { api, type Playlist, type Progress, type Summary } from "$lib/api";

  let {
    items,
    progress,
    summary,
    folder,
    onclose,
  }: {
    items: Playlist[];
    progress: Record<string, Progress>;
    summary: Summary | null;
    folder: string;
    onclose: () => void;
  } = $props();

  const R = 30;
  const C = 2 * Math.PI * R;
  let finished = $derived(Object.values(progress).filter((p) => p.status !== "working").length);
  let ratio = $derived(items.length ? finished / items.length : 0);
  let running = $derived(summary === null);
  let success = $derived(summary && !summary.cancelled && summary.saved > 0);

  // Keep the row being processed in view.
  let list: HTMLDivElement | undefined = $state();
  $effect(() => {
    const working = items.find((i) => progress[i.id]?.status === "working");
    if (!working || !list) return;
    list.querySelector(`[data-id="${CSS.escape(working.id)}"]`)?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  });

  function onkey(e: KeyboardEvent) {
    if (e.key === "Escape" && !running) onclose();
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="backdrop" transition:fade={{ duration: 250 }}></div>
<div class="wrap">
  <div
    class="sheet glass"
    role="dialog"
    aria-modal="true"
    in:scale={{ start: 0.9, duration: 500, easing: backOut }}
    out:scale={{ start: 0.95, duration: 200, easing: cubicOut }}
  >
    <header>
      <div class="ring">
        <svg width="72" height="72" viewBox="0 0 72 72">
          <circle cx="36" cy="36" r={R} class="track" />
          <circle
            cx="36"
            cy="36"
            r={R}
            class="bar"
            class:done={!running}
            class:bad={!running && !success}
            stroke-dasharray={C}
            stroke-dashoffset={C * (1 - (running ? ratio : 1))}
          />
        </svg>
        <div class="ring-center">
          {#if running}
            <span class="count" in:fade>{finished}<small>/{items.length}</small></span>
          {:else if success}
            <svg class="big-check" viewBox="0 0 24 24" width="30" height="30" in:scale={{ start: 0.4, duration: 600, easing: backOut }}
              ><path d="M5 12.5l4.5 4.5L19 7.5" /></svg
            >
          {:else}
            <svg class="big-x" viewBox="0 0 24 24" width="26" height="26" in:scale={{ start: 0.4, duration: 500, easing: backOut }}
              ><path d="M6 6l12 12M18 6 6 18" /></svg
            >
          {/if}
        </div>
      </div>
      <div class="titles">
        {#if running}
          <h2>{i18n.t.downloading}</h2>
          <p class="path" title={folder}>{folder}</p>
        {:else if summary?.cancelled}
          <h2>{i18n.t.cancelled}</h2>
          <p>{i18n.t.doneSub(summary.saved, summary.failed)}</p>
        {:else if summary}
          <h2>{i18n.t.done}</h2>
          <p>{i18n.t.doneSub(summary.saved, summary.failed)}</p>
        {/if}
      </div>
    </header>

    <div class="list" bind:this={list}>
      {#each items as item (item.id)}
        {@const p = progress[item.id]}
        <div class="row" data-id={item.id} class:active={p?.status === "working"} class:faded={!p}>
          <div class="thumb">
            {#if item.thumb}<img src={item.thumb} alt="" draggable="false" />{/if}
          </div>
          <div class="row-text">
            <div class="row-name">{item.name}</div>
            {#if p?.file}<div class="row-file">{p.file}</div>{/if}
          </div>
          <div class="status">
            {#if !p}
              <span class="dot"></span>
            {:else if p.status === "working"}
              <Spinner size={14} />
            {:else if p.status === "done"}
              <span class="res" in:scale={{ start: 0.6, duration: 400, easing: backOut }}>{p.width}×{p.height}</span>
            {:else if p.status === "error"}
              <span class="err" in:fade>{i18n.t.errors[p.error ?? ""] ?? i18n.t.errors.unknown}</span>
            {:else}
              <span class="dot"></span>
            {/if}
          </div>
        </div>
      {/each}
    </div>

    <footer>
      {#if running}
        <button class="btn" onclick={() => api.cancelDownload()}>{i18n.t.stop}</button>
      {:else}
        <button class="btn ghost" onclick={onclose}>{i18n.t.close}</button>
        {#if summary && summary.saved > 0}
          <button class="btn primary" onclick={() => api.openFolder(folder)}>
            <svg width="16" height="16" viewBox="0 0 24 24"
              ><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" stroke="currentColor" stroke-width="2" fill="none" stroke-linejoin="round" /></svg
            >
            {i18n.t.openFolder}
          </button>
        {/if}
      {/if}
    </footer>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    background: rgba(0, 0, 0, 0.5);
    backdrop-filter: blur(6px);
  }
  .wrap {
    position: fixed;
    inset: 0;
    z-index: 51;
    display: grid;
    place-items: center;
    padding: 40px;
    pointer-events: none;
  }
  .sheet {
    pointer-events: auto;
    width: min(560px, 100%);
    max-height: min(640px, 100%);
    display: flex;
    flex-direction: column;
    border-radius: 22px;
    background: rgba(24, 24, 30, 0.82);
    overflow: hidden;
  }
  header {
    display: flex;
    align-items: center;
    gap: 18px;
    padding: 24px 24px 18px;
  }
  .ring {
    position: relative;
    flex: none;
  }
  .ring svg {
    transform: rotate(-90deg);
    display: block;
  }
  .track {
    fill: none;
    stroke: rgba(255, 255, 255, 0.08);
    stroke-width: 6;
  }
  .bar {
    fill: none;
    stroke: var(--accent);
    stroke-width: 6;
    stroke-linecap: round;
    transition:
      stroke-dashoffset 0.6s var(--ease-out),
      stroke 0.3s;
    filter: drop-shadow(0 0 6px rgba(62, 224, 143, 0.5));
  }
  .bar.bad {
    stroke: var(--muted);
    filter: none;
  }
  .ring-center {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
  }
  .count {
    font-weight: 700;
    font-size: 17px;
    font-variant-numeric: tabular-nums;
  }
  .count small {
    color: var(--muted);
    font-weight: 500;
    font-size: 12px;
  }
  .big-check {
    transform: none;
  }
  .big-check path,
  .big-x path {
    fill: none;
    stroke-width: 3;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .big-check path {
    stroke: var(--accent);
    stroke-dasharray: 22;
    animation: draw 0.6s var(--ease-out) 0.1s both;
  }
  .big-x path {
    stroke: var(--muted);
  }
  .titles {
    min-width: 0;
  }
  h2 {
    font-size: 19px;
    font-weight: 700;
    letter-spacing: -0.01em;
  }
  .titles p {
    margin-top: 3px;
    color: var(--muted);
    font-size: 13px;
  }
  .path {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    direction: rtl;
    text-align: left;
  }
  .list {
    flex: 1;
    overflow-y: auto;
    padding: 4px 14px;
    border-top: 1px solid var(--border);
    border-bottom: 1px solid var(--border);
    background: rgba(0, 0, 0, 0.15);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 10px;
    border-radius: 10px;
    transition:
      background 0.3s,
      opacity 0.3s;
  }
  .row.active {
    background: var(--surface-2);
  }
  .row.faded {
    opacity: 0.5;
  }
  .thumb {
    width: 38px;
    height: 38px;
    border-radius: 7px;
    overflow: hidden;
    flex: none;
    background: #1b1b22;
  }
  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .row-text {
    flex: 1;
    min-width: 0;
  }
  .row-name,
  .row-file {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .row-name {
    font-weight: 500;
  }
  .row-file {
    color: var(--faint);
    font-size: 11.5px;
  }
  .status {
    flex: none;
    display: flex;
    align-items: center;
    color: var(--muted);
  }
  .res {
    font-size: 11.5px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    padding: 3px 8px;
    border-radius: 99px;
    color: var(--accent);
    background: rgba(62, 224, 143, 0.12);
  }
  .err {
    font-size: 12px;
    color: var(--danger);
  }
  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--faint);
    margin-right: 4px;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    padding: 16px 20px;
  }
  @keyframes draw {
    from {
      stroke-dashoffset: 22;
    }
    to {
      stroke-dashoffset: 0;
    }
  }
</style>
