<script lang="ts">
  import Hints from "./Hints.svelte";
  import { valueLabel, type SettingsLine } from "$lib/game-settings";
  import type { InputMode } from "$lib/input/gamepad-mapping";

  type Props = {
    title: string;
    lines: SettingsLine[] | null;
    focusedIndex: number;
    mode: InputMode;
    note?: string | null;
    onFocus: (index: number) => void;
    onActivate: (index: number) => void;
    onStep: (index: number, direction: -1 | 1) => void;
    onClose: () => void;
  };

  let { title, lines, focusedIndex, mode, note = null, onFocus, onActivate, onStep, onClose }: Props = $props();

  const rows: HTMLElement[] = [];

  $effect(() => {
    rows[focusedIndex]?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  });

  const focused = $derived(lines?.[focusedIndex] ?? null);
</script>

<div class="backdrop" role="presentation" onclick={onClose}></div>
<div class="sheet" role="dialog" aria-label="{title} settings">
  <header>
    <p class="game">{title}</p>
    <h2>Game settings</h2>
  </header>
  <div class="list">
    {#if lines === null}
      <p class="message">Reading the game's settings…</p>
    {:else if lines.length === 0}
      <p class="message">This game has no settings to change.</p>
    {:else}
      {#each lines as line, index (line.kind === "setting" ? line.setting.env : line.kind)}
        {#if line.kind === "setting" && line.section}
          <h3>{line.section}</h3>
        {/if}
        <div
          class="row"
          class:focused={index === focusedIndex}
          class:action={line.kind !== "setting"}
          role="button"
          tabindex="-1"
          bind:this={rows[index]}
          onpointerenter={() => onFocus(index)}
          onclick={() => onActivate(index)}
          onkeydown={() => {}}
        >
          {#if line.kind === "setting"}
            <span class="label">{line.setting.label}</span>
            {#if line.setting.kind === "toggle"}
              <span class="switch" class:on={line.setting.value === line.setting.on} aria-hidden="true"><span class="knob"></span></span>
            {:else}
              <span class="value">
                <button type="button" class="arrow" aria-label="Previous" tabindex="-1" onclick={(event) => { event.stopPropagation(); onStep(index, -1); }}>‹</button>
                <span class="current">{valueLabel(line.setting)}</span>
                <button type="button" class="arrow" aria-label="Next" tabindex="-1" onclick={(event) => { event.stopPropagation(); onStep(index, 1); }}>›</button>
              </span>
            {/if}
          {:else if line.kind === "more"}
            <span class="label">More settings</span>
            <span class="value">{line.hidden}</span>
          {:else}
            <span class="label">Reset to tested defaults</span>
          {/if}
        </div>
      {/each}
    {/if}
  </div>
  {#if note}
    <p class="note" role="status">{note}</p>
  {:else if focused?.kind === "setting" && focused.setting.note}
    <p class="note">{focused.setting.note}</p>
  {:else}
    <p class="note">Saved for this game, wherever you start it from. Lounge starts it without nxnative's settings window.</p>
  {/if}
  <div class="hints">
    <Hints
      {mode}
      hints={[
        { action: "navigate", label: "Move · Change" },
        { action: "confirm", label: focused?.kind === "setting" ? "Change" : "Select" },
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
    width: min(560px, calc(100vw - 48px));
    max-height: calc(100vh - 96px);
    padding: 24px;
    border-radius: 24px;
    background: #1c1c20;
    border: 1px solid rgba(255, 255, 255, 0.12);
    box-shadow: 0 30px 80px rgba(0, 0, 0, 0.55);
    display: flex;
    flex-direction: column;
    gap: 12px;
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

  .list {
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 4px;
    scrollbar-width: none;
  }

  h3 {
    margin: 14px 16px 4px;
    font-size: 13px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-tertiary);
  }

  .row {
    flex: none;
    min-height: 52px;
    padding: 0 16px;
    border-radius: 14px;
    font-size: 16px;
    font-weight: 500;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    cursor: pointer;
    transition:
      background 0.15s ease,
      color 0.15s ease;
  }

  .row.action {
    color: var(--text-secondary, rgba(255, 255, 255, 0.75));
  }

  .row.focused {
    background: var(--text);
    color: var(--bg);
    font-weight: 600;
  }

  .value {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 15px;
    color: var(--text-tertiary);
  }

  .row.focused .value {
    color: rgba(10, 10, 12, 0.65);
  }

  .current {
    min-width: 90px;
    text-align: center;
  }

  .arrow {
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: inherit;
    font-size: 20px;
    line-height: 1;
    cursor: pointer;
    opacity: 0;
  }

  .row.focused .arrow {
    opacity: 1;
  }

  .switch {
    width: 46px;
    height: 28px;
    padding: 3px;
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.18);
    display: flex;
    transition: background 0.15s ease;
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
