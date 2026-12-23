<script lang="ts">
  import Hints, { type HintAction } from "./Hints.svelte";
  import { controllerDetail, controllerName, playerLights } from "$lib/controllers";
  import type { InputMode } from "$lib/input/gamepad-mapping";
  import type { Controller, GameSetting, PhoneLink } from "$lib/types";

  type Props = {
    title: string;
    controllers: Controller[];
    pinged: ReadonlySet<string>;
    /** A Switch game's "Press a button to join", null for other games. */
    join: GameSetting | null;
    /** Which row the controller is on: "join", "layout", or null for none. */
    focused: "join" | "layout" | null;
    /** The players in the PlayStation layout, null when the game can't swap buttons. */
    layout?: number[] | null;
    layoutIndex?: number;
    /** The phones' page, for a Switch game on the Mac: null while it starts, a message when it can't. */
    phones?: PhoneLink | string | null;
    mode: InputMode;
    note?: string | null;
    onToggleJoin: () => void;
    onToggleLayout?: (player: number) => void;
    onClose: () => void;
    onHint: (action: HintAction) => void;
  };

  let {
    title,
    controllers,
    pinged,
    join,
    focused,
    layout = null,
    layoutIndex = 0,
    phones = undefined,
    mode,
    note = null,
    onToggleJoin,
    onToggleLayout = () => {},
    onClose,
    onHint,
  }: Props = $props();

  const LAYOUT_PLAYERS = [1, 2, 3, 4];

  const joinOn = $derived(join !== null && join.value === join.on);

  let body = $state<HTMLElement>();

  // The first row shows the sheet from its top, the last one down to its end.
  $effect(() => {
    if (focused) {
      body?.scrollTo({ top: focused === "layout" ? body.scrollHeight : 0, behavior: "smooth" });
    }
  });
</script>

<div class="backdrop" role="presentation" onclick={onClose}></div>
<div class="sheet surface" role="dialog" aria-label="Players">
  <header>
    <p class="game">{title}</p>
    <h2>Players</h2>
  </header>

  <!-- Scrolls on the smallest screens; the note and the hints stay in view. -->
  <div class="body" bind:this={body}>
    {#if controllers.length === 0}
      <p class="message">No controller is connected. Turn one on, or plug it in.</p>
    {:else}
      <ul class="cards">
        {#each controllers as controller (controller.id)}
          <li class="card" class:pinged={pinged.has(controller.id)}>
            <span class="number" aria-label="Player {controller.player}">{controller.player}</span>
            <span class="name">{controllerName(controller)}</span>
            {#if controllerDetail(controller)}
              <span class="detail">{controllerDetail(controller)}</span>
            {/if}
            {#if controller.kind === "dualsense"}
              <span class="lights" aria-hidden="true">
                {#each playerLights(controller.player) as lit, index (index)}
                  <span class="light" class:lit></span>
                {/each}
              </span>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}

    {#if phones !== undefined}
      <section class="phones" aria-label="Phones as controllers">
        {#if phones === null}
          <p class="phones-text">Getting the phones' page ready…</p>
        {:else if typeof phones === "string"}
          <p class="phones-text">{phones}</p>
        {:else}
          <div class="qr" aria-hidden="true">{@html phones.qrSvg}</div>
          <div class="phones-text">
            <p class="phones-title">Play with a phone</p>
            <p>Scan this code with the phone's camera. The phone has to be on the same Wi-Fi as this Mac, and turned sideways.</p>
            <p class="url">{phones.url.replace(/\?.*$/, "")}</p>
          </div>
        {/if}
      </section>
    {/if}

    {#if join}
      <button type="button" class="row" class:focused={focused === "join"} onclick={onToggleJoin}>
        <span class="text">
          <span class="label">{join.label}</span>
          <span class="description">
            {joinOn
              ? "In the game, each player presses a button to join, in the order you choose."
              : "The game numbers the controllers in the order macOS lists them, which may not be Lounge's."}
          </span>
        </span>
        <span class="switch" class:on={joinOn} aria-hidden="true"><span class="knob"></span></span>
      </button>
    {/if}

    {#if layout}
      <div class="layout-row" class:focused={focused === "layout"}>
        <span class="text">
          <span class="label">Button layout</span>
          <span class="description">PlayStation swaps A and B, X and Y, so ✕ is A. Player numbers are the game's, shown by a DualSense's lights in game.</span>
        </span>
        <div class="layout-players">
          {#each LAYOUT_PLAYERS as player, index (player)}
            {@const playstation = layout.includes(player)}
            <button
              type="button"
              class="layout-chip"
              class:focused={focused === "layout" && index === layoutIndex}
              aria-pressed={playstation}
              onclick={() => onToggleLayout(player)}
            >
              <span class="chip-player">{player}</span>
              <span class="chip-layout">{playstation ? "✕ PlayStation" : "A Nintendo"}</span>
            </button>
          {/each}
        </div>
      </div>
    {/if}
  </div>

  {#if note}
    <p class="note" role="status">{note}</p>
  {:else}
    <p class="note">Press a button on a controller to find its card. A DualSense shows its number with the white lights under its touchpad.</p>
  {/if}

  <div class="hints">
    <Hints
      {mode}
      onPress={onHint}
      hints={[
        ...(join || layout ? [{ action: "navigate" as const, label: "Move" }, { action: "confirm" as const, label: focused === "layout" ? "Change layout" : "Turn on or off" }] : []),
        { action: "back", label: "Close" },
      ]}
    />
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 20;
    background: rgba(10, 10, 12, 0.55);
    animation: appear 0.2s var(--ease);
  }

  .sheet {
    position: fixed;
    z-index: 21;
    left: 50%;
    top: 50%;
    width: min(7.7748rem, calc(100vw - 0.4898rem));
    /* Tall enough for four controllers, a phone and both settings without scrolling. */
    max-height: calc(100vh - 0.248rem);
    padding: 0.1984rem;
    display: flex;
    flex-direction: column;
    gap: 0.1116rem;
    transform: translate(-50%, -50%);
    animation: rise 0.22s var(--ease);
  }

  header {
    margin: 0 0.0434rem;
  }

  .body {
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 0.1116rem;
    scrollbar-width: none;
  }

  .body > :global(*) {
    flex: none;
  }

  .game {
    margin: 0;
    font-size: 0.1426rem;
    font-weight: 600;
    color: var(--text-tertiary);
  }

  h2 {
    margin: 0.0186rem 0 0;
    font-size: 0.248rem;
    font-weight: 700;
  }

  .cards {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(1.6368rem, 1fr));
    gap: 0.124rem;
  }

  .card {
    padding: 0.0868rem 0.124rem;
    border-radius: 0.186rem;
    background: rgba(255, 255, 255, 0.06);
    border: 0.0186rem solid transparent;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-content: center;
    align-items: center;
    column-gap: 0.1116rem;
    transition:
      border-color 0.2s ease,
      background 0.2s ease,
      transform 0.2s var(--ease);
  }

  .card.pinged {
    border-color: var(--text);
    background: rgba(255, 255, 255, 0.14);
    transform: scale(1.04);
  }

  .number {
    grid-row: span 3;
    font-size: 0.3472rem;
    font-weight: 700;
    line-height: 1;
  }

  .name {
    font-size: 0.155rem;
    font-weight: 600;
  }

  .detail {
    font-size: 0.1426rem;
    color: var(--text-tertiary);
  }

  .lights {
    margin-top: 0.0372rem;
    display: flex;
    gap: 0.0496rem;
  }

  .light {
    width: 0.1054rem;
    height: 0.0434rem;
    border-radius: 0.0186rem;
    background: rgba(255, 255, 255, 0.14);
  }

  .light.lit {
    background: #fff;
    box-shadow: 0 0 0.062rem rgba(255, 255, 255, 0.8);
  }

  .phones {
    padding: 0.0992rem;
    border-radius: 0.186rem;
    background: rgba(255, 255, 255, 0.06);
    display: flex;
    align-items: center;
    gap: 0.186rem;
  }

  .qr {
    flex: none;
    width: 0.992rem;
    height: 0.992rem;
    padding: 0.062rem;
    border-radius: 0.124rem;
    background: #fff;
  }

  .qr :global(svg) {
    width: 100%;
    height: 100%;
    display: block;
  }

  .phones-text {
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 0.0372rem;
    font-size: 0.1426rem;
    line-height: 1.45;
    color: var(--text-tertiary);
  }

  .phones-text p {
    margin: 0;
  }

  .phones-title {
    font-size: 0.1612rem;
    font-weight: 600;
    color: var(--text);
  }

  .url {
    font-family: ui-monospace, monospace;
    font-size: 0.1426rem;
  }

  .layout-row {
    padding: 0.0868rem 0.1612rem;
    border-radius: 0.1426rem;
    background: rgba(255, 255, 255, 0.06);
    display: flex;
    flex-direction: column;
    gap: 0.0744rem;
    border: 0.0186rem solid transparent;
  }

  .layout-row.focused {
    border-color: rgba(255, 255, 255, 0.35);
  }

  .layout-players {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 0.0806rem;
  }

  .layout-chip {
    padding: 0.0496rem 0.062rem;
    border: 0;
    border-radius: 0.124rem;
    background: rgba(255, 255, 255, 0.08);
    color: inherit;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.0186rem;
    cursor: pointer;
  }

  .layout-chip.focused {
    background: var(--text);
    color: var(--bg);
  }

  .chip-player {
    font-size: 0.2046rem;
    font-weight: 700;
  }

  .chip-layout {
    font-size: 0.1426rem;
    opacity: 0.8;
  }

  .row {
    min-height: 0.558rem;
    padding: 0.0744rem 0.1612rem;
    border: 0;
    border-radius: 0.1426rem;
    background: rgba(255, 255, 255, 0.06);
    color: inherit;
    text-align: left;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.1612rem;
    cursor: pointer;
  }

  .row.focused {
    background: var(--text);
    color: var(--bg);
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 0.031rem;
  }

  .label {
    font-size: 0.1612rem;
    font-weight: 600;
  }

  .description {
    font-size: 0.1426rem;
    line-height: 1.4;
    opacity: 0.7;
  }

  .switch {
    flex: none;
    width: 0.4712rem;
    height: 0.2852rem;
    padding: 0.031rem;
    border-radius: 0.1426rem;
    background: rgba(255, 255, 255, 0.18);
    display: flex;
  }

  .row.focused .switch {
    background: rgba(10, 10, 12, 0.2);
  }

  .switch.on,
  .row.focused .switch.on {
    background: #30d158;
  }

  .knob {
    width: 0.2232rem;
    height: 0.2232rem;
    border-radius: 50%;
    background: #fff;
    transition: transform 0.15s ease;
  }

  .switch.on .knob {
    transform: translateX(0.186rem);
  }

  .message,
  .note {
    margin: 0 0.0434rem;
    font-size: 0.1426rem;
    line-height: 1.45;
    color: var(--text-tertiary);
  }

  .message {
    padding: 0.1612rem 0;
    font-size: 0.155rem;
  }

  @keyframes appear {
    from {
      opacity: 0;
    }
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translate(-50%, -46%);
    }
  }
</style>
