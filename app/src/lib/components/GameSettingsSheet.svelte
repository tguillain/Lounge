<script lang="ts">
  import Hints, { type HintAction } from "./Hints.svelte";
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
    onHint: (action: HintAction) => void;
  };

  let { title, lines, focusedIndex, mode, note = null, onFocus, onActivate, onStep, onClose, onHint }: Props = $props();

  const rows: HTMLElement[] = [];
  let list = $state<HTMLElement>();

  $effect(() => {
    // The first row brings back the heading above it.
    if (focusedIndex === 0) {
      list?.scrollTo({ top: 0, behavior: "smooth" });
    } else {
      rows[focusedIndex]?.scrollIntoView({ block: "nearest", behavior: "smooth" });
    }
  });

  const focused = $derived(lines?.[focusedIndex] ?? null);
</script>

<div class="backdrop" role="presentation" onclick={onClose}></div>
<div class="sheet surface" role="dialog" aria-label="{title} settings">
  <header>
    <p class="game">{title}</p>
    <h2>Game settings</h2>
  </header>
  <div class="list" bind:this={list}>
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
      onPress={onHint}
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
    width: min(9.24rem, calc(100vw - 0.79rem));
    max-height: calc(100vh - 1.58rem);
    padding: 0.4rem;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    transform: translate(-50%, -50%);
    animation: rise 0.22s var(--ease);
  }

  header {
    margin: 0 0.07rem;
  }

  .game {
    margin: 0;
    font-size: 0.23rem;
    font-weight: 600;
    color: var(--text-tertiary);
  }

  h2 {
    margin: 0.03rem 0 0;
    font-size: 0.4rem;
    font-weight: 700;
  }

  .list {
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 0.07rem;
    scrollbar-width: none;
  }

  h3 {
    margin: 0.23rem 0.26rem 0.07rem;
    font-size: 0.23rem;
    font-weight: 600;
    color: var(--text-tertiary);
  }

  .row {
    flex: none;
    min-height: 0.86rem;
    padding: 0 0.26rem;
    border-radius: 0.23rem;
    font-size: 0.26rem;
    font-weight: 500;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.26rem;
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
    gap: 0.1rem;
    font-size: 0.25rem;
    color: var(--text-tertiary);
  }

  .row.focused .value {
    color: rgba(10, 10, 12, 0.65);
  }

  .current {
    min-width: 1.49rem;
    text-align: center;
  }

  .arrow {
    width: 0.46rem;
    height: 0.46rem;
    border: 0;
    border-radius: 0.13rem;
    background: transparent;
    color: inherit;
    font-size: 0.33rem;
    line-height: 1;
    cursor: pointer;
    opacity: 0;
  }

  .row.focused .arrow {
    opacity: 1;
  }

  .switch {
    width: 0.76rem;
    height: 0.46rem;
    padding: 0.05rem;
    border-radius: 0.23rem;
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
    width: 0.36rem;
    height: 0.36rem;
    border-radius: 50%;
    background: #fff;
    transition: transform 0.15s ease;
  }

  .switch.on .knob {
    transform: translateX(0.3rem);
  }

  .message,
  .note {
    margin: 0 0.07rem;
    font-size: 0.23rem;
    line-height: 1.45;
    color: var(--text-tertiary);
  }

  .message {
    padding: 0.26rem 0;
    font-size: 0.25rem;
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
