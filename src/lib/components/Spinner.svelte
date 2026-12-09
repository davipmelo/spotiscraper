<script lang="ts">
  let { size = 18, color = "currentColor" }: { size?: number; color?: string } = $props();
</script>

<!-- macOS-style 12-spoke activity indicator -->
<span class="spin" style="width:{size}px;height:{size}px;color:{color}" aria-hidden="true">
  {#each Array(12) as _, i}
    <i style="transform:rotate({i * 30}deg);animation-delay:{(i - 12) * (1 / 12)}s"></i>
  {/each}
</span>

<style>
  .spin {
    position: relative;
    display: inline-block;
    flex: none;
  }
  i {
    position: absolute;
    left: 50%;
    top: 0;
    width: 9%;
    height: 28%;
    margin-left: -4.5%;
    border-radius: 99px;
    background: currentColor;
    transform-origin: 50% 178%;
    animation: fade 1s linear infinite;
  }
  @keyframes fade {
    from {
      opacity: 1;
    }
    to {
      opacity: 0.15;
    }
  }
</style>
