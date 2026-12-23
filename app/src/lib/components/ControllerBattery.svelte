<script lang="ts">
  import { batteryTone } from "$lib/battery";
  import type { Battery } from "$lib/types";

  let { battery }: { battery: Battery | null } = $props();
</script>

{#if battery}
  <span class="battery {batteryTone(battery)}">
    <span class="cell" aria-hidden="true"><span style:width="{battery.percent}%"></span></span>
    <span class="percent">{battery.percent}%</span>
  </span>
{/if}

<style>
  .battery {
    display: flex;
    align-items: center;
    gap: 0.08rem;
    font-weight: 600;
  }

  .cell {
    position: relative;
    flex: none;
    width: 0.25rem;
    height: 0.13rem;
    padding: 0.015rem;
    border: 0.015rem solid rgba(255, 255, 255, 0.8);
    border-radius: 0.04rem;
  }

  .cell::after {
    content: "";
    position: absolute;
    right: -0.04rem;
    top: 0.025rem;
    width: 0.02rem;
    height: 0.05rem;
    border-radius: 0 0.02rem 0.02rem 0;
    background: rgba(255, 255, 255, 0.8);
  }

  .cell span {
    display: block;
    height: 100%;
    min-width: 0.02rem;
    border-radius: 0.015rem;
    background: var(--text);
  }

  .charging .cell span {
    background: var(--live);
  }

  .low .cell span {
    background: #ff453a;
  }

  .percent {
    font-variant-numeric: tabular-nums;
  }

  .low .percent {
    color: #ff8a80;
  }
</style>
