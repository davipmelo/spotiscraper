<script lang="ts" generics="T extends string">
  interface Option {
    value: T;
    label: string;
  }
  let {
    options,
    value = $bindable(),
    size = "md",
  }: { options: Option[]; value: T; size?: "sm" | "md" } = $props();

  let buttons: HTMLButtonElement[] = $state([]);
  let pill = $state({ x: 0, w: 0, ready: false });

  function measure() {
    const i = options.findIndex((o) => o.value === value);
    const b = buttons[i];
    if (b) pill = { x: b.offsetLeft, w: b.offsetWidth, ready: true };
  }

  $effect(() => {
    // Re-measure when the value or the labels (language) change.
    value;
    options.map((o) => o.label).join();
    requestAnimationFrame(measure);
  });
</script>

<svelte:window onresize={measure} />

<div class="seg {size}" role="tablist">
  <span class="pill" class:ready={pill.ready} style="transform:translateX({pill.x}px);width:{pill.w}px"></span>
  {#each options as o, i (o.value)}
    <button
      bind:this={buttons[i]}
      role="tab"
      aria-selected={value === o.value}
      class:active={value === o.value}
      onclick={() => (value = o.value)}>{o.label}</button
    >
  {/each}
</div>

<style>
  .seg {
    position: relative;
    display: inline-flex;
    padding: 3px;
    border-radius: 11px;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid var(--border);
  }
  .pill {
    position: absolute;
    top: 3px;
    bottom: 3px;
    left: 0;
    border-radius: 8px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.16), rgba(255, 255, 255, 0.09));
    box-shadow:
      0 1px 0 rgba(255, 255, 255, 0.1) inset,
      0 2px 8px rgba(0, 0, 0, 0.35);
    opacity: 0;
  }
  .pill.ready {
    opacity: 1;
    transition:
      transform 0.5s var(--spring),
      width 0.5s var(--spring);
  }
  button {
    position: relative;
    z-index: 1;
    height: 30px;
    padding: 0 14px;
    border-radius: 8px;
    color: var(--muted);
    font-weight: 500;
    transition: color 0.25s;
  }
  button:hover,
  button.active {
    color: var(--text);
  }
  .sm button {
    height: 24px;
    padding: 0 10px;
    font-size: 12px;
  }
  .sm {
    border-radius: 9px;
  }
  .sm .pill {
    border-radius: 6px;
  }
</style>
