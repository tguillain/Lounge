<script lang="ts" module>
  export type Tab = "home" | "library" | "stats";
</script>

<script lang="ts">
  import BatteryIndicator from "./BatteryIndicator.svelte";
  import type { InputMode } from "$lib/input/gamepad-mapping";

  type Props = { current: Tab | null; mode: InputMode; clock: string; onTab: (tab: Tab) => void };

  let { current, mode, clock, onTab }: Props = $props();

  const TABS: { id: Tab; label: string }[] = [
    { id: "home", label: "Home" },
    { id: "library", label: "Library" },
    { id: "stats", label: "Stats" },
  ];
  const SHOULDERS: Record<InputMode, [string, string]> = { playstation: ["L1", "R1"], xbox: ["LB", "RB"], keyboard: ["Q", "E"] };
</script>

<header>
  <div class="status"><BatteryIndicator /></div>
  <div class="tabs">
    <span class="shoulder" aria-hidden="true">{SHOULDERS[mode][0]}</span>
    <nav aria-label="Main navigation">
      {#each TABS as tab (tab.id)}
        <button
          type="button"
          class:active={current === tab.id}
          aria-current={current === tab.id ? "page" : undefined}
          onclick={() => onTab(tab.id)}>{tab.label}</button
        >
      {/each}
    </nav>
    <span class="shoulder" aria-hidden="true">{SHOULDERS[mode][1]}</span>
  </div>
  <span class="clock">{clock}</span>
</header>

<style>
  header {
    position: absolute;
    z-index: 5;
    left: var(--gutter);
    right: var(--gutter);
    top: 0.46rem;
    height: 0.68rem;
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
    align-items: center;
  }

  .status {
    display: flex;
  }

  .tabs {
    display: flex;
    align-items: center;
    gap: 0.2rem;
  }

  .shoulder {
    width: 0.56rem;
    height: 0.4rem;
    border-radius: 0.12rem;
    background: rgba(20, 20, 23, 0.55);
    box-shadow: inset 0 0 0 0.01rem rgba(255, 255, 255, 0.2);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 0.23rem;
    font-weight: 600;
  }

  nav {
    height: 0.68rem;
    padding: 0.06rem;
    border-radius: 0.34rem;
    display: flex;
    gap: 0.04rem;
    background: var(--surface-glass);
    backdrop-filter: blur(0.32rem) saturate(1.5);
    box-shadow:
      inset 0 0.01rem 0 rgba(255, 255, 255, 0.2),
      inset 0 0 0 0.005rem rgba(255, 255, 255, 0.14);
  }

  button {
    height: 0.56rem;
    padding: 0 0.34rem;
    border: 0;
    border-radius: 0.28rem;
    background: transparent;
    font-size: 0.29rem;
    font-weight: 500;
    color: var(--text-secondary);
    cursor: pointer;
    transition:
      background-color 0.16s ease,
      color 0.16s ease;
  }

  button.active {
    background: rgba(255, 255, 255, 0.22);
    color: var(--text);
    font-weight: 600;
  }

  .clock {
    justify-self: end;
    font-size: 0.31rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
</style>
