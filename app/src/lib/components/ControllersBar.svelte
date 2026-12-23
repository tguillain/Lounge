<script lang="ts">
  import { batteryDescription } from "$lib/battery";
  import { controllerName, shownControllers } from "$lib/controllers";
  import type { Controller } from "$lib/types";
  import ControllerBattery from "./ControllerBattery.svelte";
  import Icon from "./Icon.svelte";
  import PlayerLights from "./PlayerLights.svelte";

  let { controllers }: { controllers: Controller[] } = $props();

  const shown = $derived(shownControllers(controllers));
  const describe = (controller: Controller): string =>
    [`Player ${controller.player}: ${controllerName(controller)}`, ...(controller.battery ? [batteryDescription(controller.battery)] : [])].join(", ");
</script>

<div class="bar">
  <Icon name="gamepad" size={25} />
  {#each shown.list as controller (controller.id)}
    <span class="pad" role="img" aria-label={describe(controller)} title={describe(controller)}>
      <span class="player" class:lit={controller.kind === "dualsense"}>
        {controller.player}
        {#if controller.kind === "dualsense"}
          <PlayerLights player={controller.player} />
        {/if}
      </span>
      <ControllerBattery battery={controller.battery} />
    </span>
  {/each}
  {#if shown.more > 0}
    <span class="player">+{shown.more}</span>
  {/if}
</div>

<style>
  .bar {
    display: flex;
    align-items: center;
    gap: 0.2rem;
    font-size: 0.15rem;
  }

  .pad {
    display: flex;
    align-items: center;
    gap: 0.08rem;
  }

  /* As wide as its lights, which hang under the number so that the numbers of
     all the controllers stay on one line. */
  .player.lit {
    width: 0.37rem;
  }

  .player.lit :global(span) {
    position: absolute;
    left: 0;
    top: calc(100% + 0.04rem);
  }

  .player {
    position: relative;
    min-width: 0.08rem;
    text-align: center;
    color: var(--text-tertiary);
    font-size: 0.13rem;
    line-height: 1;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }
</style>
