<script lang="ts">
  import { onMount } from "svelte";
  import { watchControllerBattery } from "$lib/api";
  import { batteryDescription, batteryTone } from "$lib/battery";
  import type { Battery } from "$lib/types";
  import Icon from "./Icon.svelte";

  let battery = $state<Battery | null>(null);

  onMount(() => {
    const stop = watchControllerBattery((next) => (battery = next));
    return () => {
      stop.then((unwatch) => unwatch());
    };
  });
</script>

{#if battery}
  {@const tone = batteryTone(battery)}
  <span class="battery {tone}" role="img" aria-label={batteryDescription(battery)} title={batteryDescription(battery)}>
    <Icon name="gamepad" size={40} />
    <span class="cell" aria-hidden="true">
      <span class="fill" style:width="{battery.percent}%"></span>
      {#if battery.charging}
        <svg class="bolt" viewBox="0 0 10 16" fill="currentColor"><path d="M6 0L0 9h3.5L3 16l7-10H6.2L6 0z" /></svg>
      {/if}
    </span>
    <span class="percent">{battery.percent}%</span>
  </span>
{/if}

<style>
  .battery {
    display: inline-flex;
    align-items: center;
    gap: 0.14rem;
    color: var(--text);
    font-size: 0.25rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .cell {
    position: relative;
    width: 0.4rem;
    height: 0.2rem;
    padding: 0.02rem;
    border: 0.02rem solid rgba(255, 255, 255, 0.8);
    border-radius: 0.06rem;
    display: block;
  }

  .cell::after {
    content: "";
    position: absolute;
    right: -0.06rem;
    top: 0.05rem;
    width: 0.03rem;
    height: 0.06rem;
    border-radius: 0 0.02rem 0.02rem 0;
    background: rgba(255, 255, 255, 0.8);
  }

  .fill {
    display: block;
    height: 100%;
    min-width: 0.02rem;
    border-radius: 0.02rem;
    background: var(--text);
  }

  .charging .fill {
    background: var(--on);
  }

  .low,
  .low .percent {
    color: #ff8a80;
  }

  .low .fill {
    background: #ff453a;
  }

  .bolt {
    position: absolute;
    top: 50%;
    left: 50%;
    width: auto;
    height: 0.24rem;
    color: var(--text);
    filter: drop-shadow(0 0 0.02rem rgba(0, 0, 0, 0.8));
    transform: translate(-50%, -50%);
  }
</style>
