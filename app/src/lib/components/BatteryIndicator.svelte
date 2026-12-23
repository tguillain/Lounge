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
    <Icon name="gamepad" size={25} />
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
    gap: 0.087rem;
    color: var(--text);
    font-size: 0.155rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .cell {
    position: relative;
    width: 0.248rem;
    height: 0.124rem;
    padding: 0.012rem;
    border: 0.012rem solid rgba(255, 255, 255, 0.8);
    border-radius: 0.037rem;
    display: block;
  }

  .cell::after {
    content: "";
    position: absolute;
    right: -0.037rem;
    top: 0.031rem;
    width: 0.019rem;
    height: 0.037rem;
    border-radius: 0 0.012rem 0.012rem 0;
    background: rgba(255, 255, 255, 0.8);
  }

  .fill {
    display: block;
    height: 100%;
    min-width: 0.012rem;
    border-radius: 0.012rem;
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
    height: 0.149rem;
    color: var(--text);
    filter: drop-shadow(0 0 0.012rem rgba(0, 0, 0, 0.8));
    transform: translate(-50%, -50%);
  }
</style>
