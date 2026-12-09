<script lang="ts">
  import { scale, fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { i18n } from "$lib/i18n.svelte";
  import { filters, type SortKey } from "$lib/filters.svelte";

  let { showVisibility }: { showVisibility: boolean } = $props();
  let open = $state(false);

  let options = $derived<{ value: SortKey; label: string }[]>(
    [
      { value: "default" as SortKey, label: i18n.t.sortDefault },
      { value: "name" as SortKey, label: i18n.t.sortName },
      { value: "tracks" as SortKey, label: i18n.t.sortTracks },
      { value: "owner" as SortKey, label: i18n.t.sortOwner },
      { value: "visibility" as SortKey, label: i18n.t.sortVisibility },
      { value: "cover" as SortKey, label: i18n.t.sortCover },
    ].filter((o) => showVisibility || o.value !== "visibility"),
  );
  let current = $derived(options.find((o) => o.value === filters.sortKey)?.label ?? i18n.t.sortDefault);

  function pick(k: SortKey) {
    if (filters.sortKey !== k) {
      filters.sortKey = k;
      filters.sortDir = k === "tracks" ? "desc" : "asc";
    }
    open = false;
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && (open = false)} />

<div class="wrap">
  <div class="group">
    <button class="trigger" class:on={open} onclick={() => (open = !open)} aria-expanded={open} title={i18n.t.sort}>
      <svg width="14" height="14" viewBox="0 0 24 24"
        ><path d="M7 4v16m0 0-3-3m3 3 3-3M17 20V4m0 0-3 3m3-3 3 3" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" /></svg
      >
      {#key current}<span in:fly={{ y: 6, duration: 250 }}>{current}</span>{/key}
    </button>
    <button
      class="dir"
      onclick={() => (filters.sortDir = filters.sortDir === "asc" ? "desc" : "asc")}
      title={filters.sortDir === "asc" ? i18n.t.asc : i18n.t.desc}
      aria-label={filters.sortDir === "asc" ? i18n.t.asc : i18n.t.desc}
    >
      <svg class:flip={filters.sortDir === "desc"} width="13" height="13" viewBox="0 0 24 24"
        ><path d="M12 19V5m0 0-6 6m6-6 6 6" stroke="currentColor" stroke-width="2.4" fill="none" stroke-linecap="round" stroke-linejoin="round" /></svg
      >
    </button>
  </div>

  {#if open}
    <button class="catcher" aria-label={i18n.t.close} onclick={() => (open = false)}></button>
    <div class="menu glass" role="menu" transition:scale={{ start: 0.94, duration: 220, easing: cubicOut }}>
      {#each options as o (o.value)}
        <button class="item" class:active={filters.sortKey === o.value} role="menuitemradio" aria-checked={filters.sortKey === o.value} onclick={() => pick(o.value)}>
          <span class="tick">
            {#if filters.sortKey === o.value}
              <svg width="13" height="13" viewBox="0 0 24 24" in:scale={{ start: 0.3, duration: 250 }}><path d="M5 12.5l4.5 4.5L19 7.5" stroke="currentColor" stroke-width="3" fill="none" stroke-linecap="round" stroke-linejoin="round" /></svg>
            {/if}
          </span>
          {o.label}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
  }
  .group {
    display: flex;
    height: 30px;
    border-radius: 99px;
    background: var(--surface);
    border: 1px solid var(--border);
    overflow: hidden;
  }
  .trigger,
  .dir {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--muted);
    transition:
      color 0.2s,
      background 0.2s;
  }
  .trigger {
    padding: 0 10px 0 12px;
  }
  .dir {
    padding: 0 10px;
    border-left: 1px solid var(--border);
  }
  .trigger:hover,
  .trigger.on,
  .dir:hover {
    color: var(--text);
    background: var(--surface-2);
  }
  .dir svg {
    transition: transform 0.45s var(--spring);
  }
  .dir svg.flip {
    transform: rotate(180deg);
  }
  .catcher {
    position: fixed;
    inset: 0;
    z-index: 24;
    cursor: default;
  }
  .menu {
    position: absolute;
    right: 0;
    top: 38px;
    z-index: 25;
    min-width: 210px;
    padding: 6px;
    border-radius: 14px;
    transform-origin: top right;
    background: rgba(28, 28, 36, 0.9);
  }
  .item {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 10px;
    border-radius: 8px;
    text-align: left;
    font-size: 13px;
    color: var(--muted);
    transition:
      background 0.15s,
      color 0.15s;
  }
  .item:hover {
    background: var(--accent);
    color: var(--accent-ink);
  }
  .item.active {
    color: var(--text);
  }
  .item.active:hover {
    color: var(--accent-ink);
  }
  .tick {
    width: 14px;
    display: grid;
    place-items: center;
  }
</style>
