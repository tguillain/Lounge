<script lang="ts">
  import Hints from "./Hints.svelte";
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
  }: Props = $props();

  const LAYOUT_PLAYERS = [1, 2, 3, 4];

  const joinOn = $derived(join !== null && join.value === join.on);
</script>

<div class="backdrop" role="presentation" onclick={onClose}></div>
<div class="sheet" role="dialog" aria-label="Players">
  <header>
    <p class="game">{title}</p>
    <h2>Players</h2>
  </header>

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

  {#if note}
    <p class="note" role="status">{note}</p>
  {:else}
    <p class="note">Press a button on a controller to find its card. A DualSense shows its number with the white lights under its touchpad.</p>
  {/if}

  <div class="hints">
    <Hints
      {mode}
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
    width: min(760px, calc(100vw - 48px));
    max-height: calc(100vh - 96px);
    overflow-y: auto;
    padding: 24px;
    border-radius: 24px;
    background: #1c1c20;
    border: 1px solid rgba(255, 255, 255, 0.12);
    box-shadow: 0 30px 80px rgba(0, 0, 0, 0.55);
    display: flex;
    flex-direction: column;
    gap: 16px;
    transform: translate(-50%, -50%);
    animation: rise 0.22s var(--ease);
  }

  header {
    margin: 0 4px;
  }

  .game {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
    color: var(--text-tertiary);
  }

  h2 {
    margin: 2px 0 0;
    font-size: 24px;
    font-weight: 700;
  }

  .cards {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
    gap: 12px;
  }

  .card {
    padding: 18px 16px 16px;
    border-radius: 18px;
    background: rgba(255, 255, 255, 0.06);
    border: 2px solid transparent;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    text-align: center;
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
    font-size: 40px;
    font-weight: 700;
    line-height: 1;
  }

  .name {
    font-size: 15px;
    font-weight: 600;
  }

  .detail {
    font-size: 13px;
    color: var(--text-tertiary);
  }

  .lights {
    margin-top: 6px;
    display: flex;
    gap: 5px;
  }

  .light {
    width: 10px;
    height: 4px;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.14);
  }

  .light.lit {
    background: #fff;
    box-shadow: 0 0 6px rgba(255, 255, 255, 0.8);
  }

  .phones {
    padding: 14px;
    border-radius: 18px;
    background: rgba(255, 255, 255, 0.06);
    display: flex;
    align-items: center;
    gap: 18px;
  }

  .qr {
    flex: none;
    width: 132px;
    height: 132px;
    padding: 6px;
    border-radius: 12px;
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
    gap: 6px;
    font-size: 13px;
    line-height: 1.45;
    color: var(--text-tertiary);
  }

  .phones-text p {
    margin: 0;
  }

  .phones-title {
    font-size: 16px;
    font-weight: 600;
    color: var(--text);
  }

  .url {
    font-family: ui-monospace, monospace;
    font-size: 12px;
  }

  .layout-row {
    padding: 12px 16px;
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.06);
    display: flex;
    flex-direction: column;
    gap: 10px;
    border: 2px solid transparent;
  }

  .layout-row.focused {
    border-color: rgba(255, 255, 255, 0.35);
  }

  .layout-players {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
  }

  .layout-chip {
    padding: 8px 6px;
    border: 0;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.08);
    color: inherit;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    cursor: pointer;
  }

  .layout-chip.focused {
    background: var(--text);
    color: var(--bg);
  }

  .chip-player {
    font-size: 20px;
    font-weight: 700;
  }

  .chip-layout {
    font-size: 12px;
    opacity: 0.8;
  }

  .row {
    min-height: 64px;
    padding: 10px 16px;
    border: 0;
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.06);
    color: inherit;
    text-align: left;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    cursor: pointer;
  }

  .row.focused {
    background: var(--text);
    color: var(--bg);
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .label {
    font-size: 16px;
    font-weight: 600;
  }

  .description {
    font-size: 13px;
    line-height: 1.4;
    opacity: 0.7;
  }

  .switch {
    flex: none;
    width: 46px;
    height: 28px;
    padding: 3px;
    border-radius: 14px;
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
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: #fff;
    transition: transform 0.15s ease;
  }

  .switch.on .knob {
    transform: translateX(18px);
  }

  .message,
  .note {
    margin: 0 4px;
    font-size: 13px;
    line-height: 1.45;
    color: var(--text-tertiary);
  }

  .message {
    padding: 16px 0;
    font-size: 15px;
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
