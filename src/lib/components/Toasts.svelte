<script lang="ts" module>
  type Toast = { id: number; text: string; kind: "error" | "info" };
  let toasts = $state<Toast[]>([]);
  let next = 0;

  export function toast(text: string, kind: Toast["kind"] = "error") {
    const id = next++;
    toasts.push({ id, text, kind });
    setTimeout(() => dismiss(id), 6000);
  }

  function dismiss(id: number) {
    const i = toasts.findIndex((t) => t.id === id);
    if (i >= 0) toasts.splice(i, 1);
  }
</script>

<script lang="ts">
  import { fly, fade } from "svelte/transition";
  import { flip } from "svelte/animate";
  import { backOut } from "svelte/easing";
</script>

<div class="stack" aria-live="polite">
  {#each toasts as t (t.id)}
    <button
      class="toast glass {t.kind}"
      onclick={() => dismiss(t.id)}
      animate:flip={{ duration: 350 }}
      in:fly={{ y: -24, duration: 500, easing: backOut }}
      out:fade={{ duration: 180 }}
    >
      {#if t.kind === "error"}
        <svg width="16" height="16" viewBox="0 0 24 24" aria-hidden="true"
          ><circle cx="12" cy="12" r="10" fill="currentColor" opacity=".18" /><path d="M12 7v6m0 3.5v.5" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" /></svg
        >
      {:else}
        <svg width="16" height="16" viewBox="0 0 24 24" aria-hidden="true"
          ><circle cx="12" cy="12" r="10" fill="currentColor" opacity=".18" /><path d="M12 11v6m0-10v.5" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" /></svg
        >
      {/if}
      <span>{t.text}</span>
    </button>
  {/each}
</div>

<style>
  .stack {
    position: fixed;
    top: 64px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 100;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    pointer-events: none;
    width: min(520px, calc(100% - 40px));
  }
  .toast {
    pointer-events: auto;
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 12px 16px;
    border-radius: 14px;
    text-align: left;
    font-size: 13px;
    background: rgba(30, 30, 38, 0.85);
  }
  .toast svg {
    flex: none;
    margin-top: 1px;
  }
  .error svg {
    color: var(--danger);
  }
  .info svg {
    color: var(--accent-2);
  }
</style>
