<script lang="ts">
  import { fade, fly, scale } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Logo from "./Logo.svelte";
  import Spinner from "./Spinner.svelte";
  import { i18n } from "$lib/i18n.svelte";
  import { api, type User } from "$lib/api";

  let { onlogin, onerror }: { onlogin: (u: User) => void; onerror: (msg: string) => void } = $props();
  let waiting = $state(false);

  async function signIn() {
    waiting = true;
    try {
      onlogin(await api.login());
    } catch (e) {
      const code = (e as { code?: string })?.code;
      if (code !== "CANCELLED") onerror(i18n.error(e));
    } finally {
      waiting = false;
    }
  }
</script>

<section class="login">
  <div class="logo" in:scale={{ start: 0.6, duration: 900, easing: cubicOut }}>
    <div class="glow"></div>
    <Logo size={96} />
  </div>

  <h1 in:fly={{ y: 14, duration: 700, delay: 120, easing: cubicOut }}>Spotiscraper</h1>
  <p class="tag" in:fly={{ y: 14, duration: 700, delay: 200, easing: cubicOut }}>{i18n.t.tagline}</p>

  <div class="action" in:fly={{ y: 14, duration: 700, delay: 300, easing: cubicOut }}>
    {#if !waiting}
      <div class="slot" in:scale={{ start: 0.92, duration: 400, easing: cubicOut }} out:fade={{ duration: 120 }}>
        <button class="btn primary lg" onclick={signIn}>
          <svg width="20" height="20" viewBox="0 0 24 24" aria-hidden="true"
            ><circle cx="12" cy="12" r="11" fill="currentColor" opacity=".18" /><path
              d="M6.5 9.3c3.7-1.1 8-.8 11.2 1.1M7.2 12.4c3-.9 6.5-.6 9.2 1M7.9 15.3c2.4-.6 5-.4 7.1.8"
              stroke="currentColor"
              stroke-width="1.8"
              stroke-linecap="round"
              fill="none"
            /></svg
          >
          {i18n.t.signIn}
        </button>
      </div>
    {:else}
      <div class="slot waiting" in:scale={{ start: 0.92, duration: 400, easing: cubicOut }} out:fade={{ duration: 120 }}>
        <div class="wait-row"><Spinner size={16} /> {i18n.t.waiting}</div>
        <p class="hint">{i18n.t.waitingHint}</p>
        <button class="btn ghost" onclick={() => api.cancelLogin()}>{i18n.t.cancel}</button>
      </div>
    {/if}
  </div>

  <p class="privacy" in:fade={{ duration: 800, delay: 500 }}>
    <svg width="13" height="13" viewBox="0 0 24 24" aria-hidden="true"
      ><path
        d="M7 10V7a5 5 0 0 1 10 0v3M5.5 10h13a1.5 1.5 0 0 1 1.5 1.5v8a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 19.5v-8A1.5 1.5 0 0 1 5.5 10Z"
        stroke="currentColor"
        stroke-width="2"
        fill="none"
      /></svg
    >
    {i18n.t.privacy}
  </p>
</section>

<style>
  .login {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    padding: 40px;
  }
  .logo {
    position: relative;
    margin-bottom: 28px;
    animation: float 6s ease-in-out infinite;
  }
  .glow {
    position: absolute;
    inset: -30px;
    background: radial-gradient(circle, rgba(62, 224, 143, 0.35), transparent 65%);
    filter: blur(20px);
    animation: breathe 4s ease-in-out infinite;
    z-index: -1;
  }
  h1 {
    font-size: 34px;
    font-weight: 700;
    letter-spacing: -0.03em;
    background: linear-gradient(180deg, #fff, #b9b9c4);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }
  .tag {
    margin-top: 10px;
    max-width: 380px;
    color: var(--muted);
    font-size: 15px;
  }
  .action {
    display: grid;
    margin-top: 36px;
    min-height: 120px;
    align-items: start;
    justify-items: center;
  }
  .slot {
    grid-area: 1 / 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
  }
  .wait-row {
    display: flex;
    align-items: center;
    gap: 10px;
    font-weight: 500;
    padding: 12px 18px;
    border-radius: 12px;
    background: var(--surface);
    border: 1px solid var(--border);
  }
  .hint {
    color: var(--muted);
    font-size: 13px;
    max-width: 320px;
  }
  .privacy {
    position: absolute;
    bottom: 28px;
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--faint);
    font-size: 12px;
  }
  @keyframes float {
    0%,
    100% {
      transform: translateY(0) rotate(0);
    }
    50% {
      transform: translateY(-8px) rotate(-1.5deg);
    }
  }
  @keyframes breathe {
    0%,
    100% {
      opacity: 0.6;
      transform: scale(0.95);
    }
    50% {
      opacity: 1;
      transform: scale(1.08);
    }
  }
</style>
