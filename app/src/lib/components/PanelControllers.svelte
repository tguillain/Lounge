<script lang="ts">
  import { controllerLink, controllerName, shownControllers } from "$lib/controllers";
  import type { Controller } from "$lib/types";
  import ControllerBattery from "./ControllerBattery.svelte";
  import PlayerLights from "./PlayerLights.svelte";

  let { controllers, pinged }: { controllers: Controller[]; pinged: ReadonlySet<string> } = $props();

  const shown = $derived(shownControllers(controllers));
</script>

<section class="block" aria-label="Controllers">
  <div class="title">
    <span>Controllers</span>
    <small>{controllers.length} connected{shown.more > 0 ? ` · ${shown.list.length} shown` : ""}</small>
  </div>
  <ul>
    {#each shown.list as controller (controller.id)}
      <!-- A button pressed on a controller lights its row. -->
      <li class:pinged={pinged.has(controller.id)}>
        <span class="player">
          {controller.player}
          {#if controller.kind === "dualsense"}
            <PlayerLights player={controller.player} />
          {/if}
        </span>
        <span class="who">
          <span class="name ellipsis">{controllerName(controller)}</span>
          <small>{controllerLink(controller)}</small>
        </span>
        <ControllerBattery battery={controller.battery} />
      </li>
    {/each}
  </ul>
</section>

<style>
  .block {
    gap: 0.08rem;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 0.02rem;
  }

  li {
    height: 0.52rem;
    padding: 0 0.12rem 0 0.08rem;
    border-radius: 0.16rem;
    display: flex;
    align-items: center;
    gap: 0.12rem;
    font-size: 0.14rem;
    transition: background 0.2s var(--ease);
  }

  li.pinged {
    background: rgba(255, 255, 255, 0.14);
  }

  .player {
    flex: none;
    width: 0.44rem;
    height: 0.36rem;
    border-radius: 0.08rem;
    background: var(--glass);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.04rem;
    font-size: 0.15rem;
    line-height: 1;
    font-weight: 600;
  }

  /* The batteries line up whatever their percentage. */
  li :global(.battery) {
    gap: 0.12rem;
  }

  li :global(.percent) {
    width: 0.38rem;
    text-align: right;
  }

  .who {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.25;
  }

  .name {
    font-size: 0.15rem;
    font-weight: 700;
  }
</style>
