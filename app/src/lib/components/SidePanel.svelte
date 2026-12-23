<script lang="ts">
  import type { Snippet } from "svelte";
  import "$lib/panel.css";
  import { clockLabel, dateLabel } from "$lib/format";
  import type { InputMode } from "$lib/input/gamepad-mapping";
  import BatteryIndicator from "./BatteryIndicator.svelte";
  import Hints, { type Hint, type HintAction } from "./Hints.svelte";

  type Props = {
    label: string;
    now: Date;
    mode: InputMode;
    hints: Hint[];
    /** Over a game, the shading leaves the left of it as it is and the hints sit under the panel. */
    overGame?: boolean;
    /** With several controllers, a block of the panel lists their batteries. */
    showBattery: boolean;
    onClose: () => void;
    onHint: (action: HintAction) => void;
    children: Snippet;
  };

  let { label, now, mode, hints, overGame = false, showBattery, onClose, onHint, children }: Props = $props();
</script>

<!-- A click beside the panel closes it. -->
<button type="button" class="shade" class:over-game={overGame} aria-label="Close" tabindex="-1" onclick={onClose}></button>

<aside class="side-panel" aria-label={label}>
  <header>
    <span class="when">
      <span class="clock">{clockLabel(now)}</span>
      <span class="date">{dateLabel(now)}</span>
    </span>
    {#if showBattery}
      <BatteryIndicator />
    {/if}
  </header>
  {@render children()}
  {#if overGame}
    <div class="under"><Hints {mode} {hints} onPress={onHint} /></div>
  {/if}
</aside>
{#if !overGame}
  <div class="corner"><Hints {mode} {hints} onPress={onHint} /></div>
{/if}

<style>
  .shade {
    position: fixed;
    z-index: 20;
    inset: 0;
    width: 100%;
    height: 100%;
    padding: 0;
    border: 0;
    border-radius: 0;
    background: linear-gradient(270deg, rgba(10, 10, 12, 0.9) 0, rgba(10, 10, 12, 0.82) 4.8rem, rgba(10, 10, 12, 0.6) 9rem);
    animation: appear 0.2s var(--ease);
  }

  .shade.over-game {
    background: linear-gradient(270deg, rgba(10, 10, 12, 0.72) 0, rgba(10, 10, 12, 0.6) 4.8rem, transparent 8.2rem);
  }

  .side-panel {
    position: fixed;
    z-index: 21;
    top: 0.24rem;
    bottom: 0.24rem;
    right: 0.24rem;
    width: 4.4rem;
    padding-top: 0.12rem;
    display: flex;
    flex-direction: column;
    gap: 0.12rem;
    animation: slide 0.28s var(--ease);
  }

  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 0.16rem 0.08rem;
  }

  .when {
    display: flex;
    flex-direction: column;
  }

  .clock {
    font-size: 0.52rem;
    line-height: 1;
    font-weight: 700;
    letter-spacing: -0.03em;
    font-variant-numeric: tabular-nums;
  }

  .date {
    margin-top: 0.04rem;
    font-size: 0.15rem;
    color: var(--text-tertiary);
  }

  .under {
    padding: 0.04rem 0.16rem 0.08rem;
    display: flex;
    justify-content: flex-end;
  }

  .corner {
    position: fixed;
    z-index: 21;
    left: var(--gutter);
    bottom: 0.32rem;
  }

  @keyframes appear {
    from {
      opacity: 0;
    }
  }

  @keyframes slide {
    from {
      opacity: 0;
      transform: translateX(0.4rem);
    }
  }
</style>
