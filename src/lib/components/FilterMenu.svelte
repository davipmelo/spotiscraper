<script lang="ts">
  import { scale } from "svelte/transition";
  import { backOut, cubicOut } from "svelte/easing";
  import Segmented from "./Segmented.svelte";
  import { i18n } from "$lib/i18n.svelte";
  import { filters, type CollabFilter, type CoverFilter, type SizeFilter, type VisFilter } from "$lib/filters.svelte";

  let { showVisibility }: { showVisibility: boolean } = $props();
  let open = $state(false);

  let visOpts = $derived<{ value: VisFilter; label: string }[]>([
    { value: "all", label: i18n.t.all },
    { value: "public", label: i18n.t.publicPl },
    { value: "private", label: i18n.t.privatePl },
  ]);
  let coverOpts = $derived<{ value: CoverFilter; label: string }[]>([
    { value: "all", label: i18n.t.all },
    { value: "custom", label: i18n.t.coverCustom },
    { value: "mosaic", label: i18n.t.coverMosaic },
    { value: "none", label: i18n.t.coverNone },
  ]);
  let collabOpts = $derived<{ value: CollabFilter; label: string }[]>([
    { value: "all", label: i18n.t.all },
    { value: "only", label: i18n.t.collabOnly },
    { value: "hide", label: i18n.t.collabHide },
  ]);
  let sizeOpts = $derived<{ value: SizeFilter; label: string }[]>([
    { value: "all", label: i18n.t.all },
    { value: "empty", label: i18n.t.sizeEmpty },
    { value: "small", label: i18n.t.sizeSmall },
    { value: "medium", label: i18n.t.sizeMedium },
    { value: "large", label: i18n.t.sizeLarge },
  ]);
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && (open = false)} />

<div class="wrap">
  <button class="trigger" class:on={open || filters.active > 0} onclick={() => (open = !open)} aria-expanded={open}>
    <svg width="14" height="14" viewBox="0 0 24 24"
      ><path d="M4 6h16M7 12h10M10 18h4" stroke="currentColor" stroke-width="2.4" fill="none" stroke-linecap="round" /></svg
    >
    {i18n.t.filters}
    {#if filters.active > 0}
      {#key filters.active}
        <span class="badge" in:scale={{ start: 0.4, duration: 400, easing: backOut }}>{filters.active}</span>
      {/key}
    {/if}
  </button>

  {#if open}
    <button class="catcher" aria-label={i18n.t.close} onclick={() => (open = false)}></button>
    <div class="panel glass" transition:scale={{ start: 0.94, duration: 240, easing: cubicOut }}>
      {#if showVisibility}
        <div class="row">
          <span class="label">{i18n.t.fVisibility}</span>
          <Segmented options={visOpts} bind:value={filters.visibility} size="sm" />
        </div>
      {/if}
      <div class="row">
        <span class="label">{i18n.t.fCover}</span>
        <Segmented options={coverOpts} bind:value={filters.cover} size="sm" />
      </div>
      <div class="row">
        <span class="label">{i18n.t.fSize}</span>
        <Segmented options={sizeOpts} bind:value={filters.size} size="sm" />
      </div>
      <div class="row">
        <span class="label">{i18n.t.fCollab}</span>
        <Segmented options={collabOpts} bind:value={filters.collab} size="sm" />
      </div>
      <div class="foot">
        <button class="clear" onclick={() => filters.reset()} disabled={filters.active === 0 && filters.owned && filters.followed}>
          {i18n.t.clearFilters}
        </button>
      </div>
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
  }
  .trigger {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 30px;
    padding: 0 12px;
    border-radius: 99px;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--muted);
    background: var(--surface);
    border: 1px solid var(--border);
    transition:
      color 0.2s,
      background 0.2s,
      border-color 0.2s,
      transform 0.4s var(--spring);
  }
  .trigger:hover,
  .trigger.on {
    color: var(--text);
    background: var(--surface-2);
  }
  .trigger.on {
    border-color: var(--border-strong);
  }
  .trigger:active {
    transform: scale(0.95);
  }
  .badge {
    min-width: 17px;
    height: 17px;
    padding: 0 5px;
    border-radius: 99px;
    display: grid;
    place-items: center;
    font-size: 10.5px;
    font-weight: 700;
    color: var(--accent-ink);
    background: var(--accent);
  }
  .catcher {
    position: fixed;
    inset: 0;
    z-index: 24;
    cursor: default;
  }
  .panel {
    position: absolute;
    right: 0;
    top: 38px;
    z-index: 25;
    padding: 8px;
    border-radius: 16px;
    transform-origin: top right;
    background: rgba(28, 28, 36, 0.9);
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 330px;
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 8px 8px;
    border-radius: 10px;
  }
  .row:hover {
    background: rgba(255, 255, 255, 0.03);
  }
  .label {
    color: var(--muted);
    font-size: 12.5px;
    white-space: nowrap;
  }
  .foot {
    display: flex;
    justify-content: flex-end;
    padding: 6px 6px 2px;
    margin-top: 4px;
    border-top: 1px solid var(--border);
  }
  .clear {
    font-size: 12.5px;
    color: var(--accent);
    padding: 4px 8px;
    border-radius: 7px;
    transition:
      background 0.2s,
      opacity 0.2s;
  }
  .clear:hover {
    background: rgba(62, 224, 143, 0.1);
  }
  .clear:disabled {
    opacity: 0.35;
    pointer-events: none;
  }
</style>
