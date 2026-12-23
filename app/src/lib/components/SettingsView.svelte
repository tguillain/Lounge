<script lang="ts">
  import { sectionsOf, type SettingsRow } from "$lib/settings";

  type Props = {
    rows: SettingsRow[];
    focusedIndex: number;
    note: string | null;
    onFocus: (index: number) => void;
    onActivate: (row: SettingsRow) => void;
  };

  let { rows, focusedIndex, note, onFocus, onActivate }: Props = $props();

  const groups = $derived(sectionsOf(rows));
  const buttons: HTMLButtonElement[] = [];

  let scroller = $state<HTMLElement>();

  $effect(() => {
    // The first row brings back what heads the list.
    if (focusedIndex === 0) {
      scroller?.scrollTo({ top: 0, behavior: "smooth" });
    } else {
      buttons[focusedIndex]?.scrollIntoView({ block: "nearest", behavior: "smooth" });
    }
  });
</script>

<section class="settings" aria-label="Settings">
  <h1>Settings</h1>
  <div class="scroller" bind:this={scroller}>
    {#each groups as group (group.section)}
      <h2>{group.section}</h2>
      <div class="group">
        {#each group.rows as { row, index } (row.id)}
          <button
            type="button"
            class="row"
            class:focused={index === focusedIndex}
            class:danger={row.kind === "action" && row.danger}
            class:unavailable={row.kind === "toggle" && !row.available}
            class:inert={row.kind === "action" && row.inert}
            class:highlight={row.kind !== "toggle" && row.highlight}
            role={row.kind === "toggle" ? "switch" : undefined}
            aria-checked={row.kind === "toggle" ? row.on : undefined}
            bind:this={buttons[index]}
            onpointerenter={() => onFocus(index)}
            onclick={() => onActivate(row)}
          >
            <span class="text">
              <span class="label">{row.label}</span>
              <span class="description">{row.description}</span>
            </span>
            {#if row.kind === "toggle"}
              <span class="switch" class:on={row.on} aria-hidden="true"><span class="knob"></span></span>
            {:else}
              <span class="value">
                {row.value ?? ""}
                {#if row.kind === "action" && row.action === "releases"}
                  <svg aria-hidden="true" width="0.231rem" height="0.231rem" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M7 17L17 7M8 7h9v9" /></svg>
                {:else if row.kind === "path" || (!row.danger && !row.inert)}
                  <svg aria-hidden="true" width="0.231rem" height="0.231rem" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M9 6l6 6-6 6" /></svg>
                {/if}
              </span>
            {/if}
          </button>
        {/each}
      </div>
    {/each}
    {#if note}
      <p class="note" role="status">{note}</p>
    {/if}
  </div>
</section>

<style>
  .settings {
    position: absolute;
    top: 1.4rem;
    bottom: 1.25rem;
    display: flex;
    flex-direction: column;
    left: 50%;
    width: 12.54rem;
    transform: translateX(-50%);
    gap: 0.2rem;
  }

  h1 {
    margin: 0;
    font-size: 0.73rem;
    font-weight: 700;
    letter-spacing: -0.03em;
  }

  .scroller {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    margin: 0 -0.26rem;
    padding: 0.3rem 0.26rem 0.79rem;
    scrollbar-width: none;
    /* The list fades out instead of being cut. */
    mask-image: linear-gradient(180deg, transparent, #000 0.3rem, #000 calc(100% - 0.79rem), transparent);
  }

  .scroller::-webkit-scrollbar {
    display: none;
  }

  h2 {
    margin: 0.46rem 0.33rem 0.17rem;
    font-size: 0.25rem;
    font-weight: 600;
    color: var(--text-tertiary);
  }

  .group {
    border-radius: var(--radius-panel);
    background: var(--fill-soft);
    overflow: hidden;
  }

  .row {
    /* Clear of the fades. */
    scroll-margin: 0.4rem 0 0.79rem;
    width: 100%;
    min-height: 1.19rem;
    padding: 0.23rem 0.33rem;
    border: 0;
    background: transparent;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.4rem;
    text-align: left;
    cursor: pointer;
    transition:
      background 0.15s ease,
      color 0.15s ease;
  }

  .row + .row {
    border-top: 0.01rem solid rgba(255, 255, 255, 0.08);
  }

  .row:focus-visible {
    outline: none;
  }

  .row.focused {
    background: var(--text);
    color: var(--bg);
  }

  .row.focused + .row {
    border-top-color: transparent;
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 0.05rem;
    min-width: 0;
  }

  .label {
    font-size: 0.28rem;
    font-weight: 500;
  }

  .description {
    font-size: 0.23rem;
    color: var(--text-tertiary);
  }

  .row.focused .description {
    color: rgba(10, 10, 12, 0.6);
  }

  .row.danger .label {
    color: #ff6961;
  }

  .row.danger.focused .label {
    color: #d70015;
  }

  .row.unavailable .label {
    opacity: 0.5;
  }

  .row.inert {
    cursor: default;
  }

  .row.highlight .value {
    color: var(--text);
    font-weight: 600;
  }

  .row.highlight.focused .value {
    color: var(--bg);
  }

  .value {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    gap: 0.1rem;
    font-size: 0.25rem;
    color: var(--text-tertiary);
  }

  .row.focused .value {
    color: rgba(10, 10, 12, 0.6);
  }

  .switch {
    flex-shrink: 0;
    position: relative;
    width: 0.86rem;
    height: 0.53rem;
    border-radius: 999px;
    background: rgba(120, 120, 128, 0.36);
    transition: background 0.2s ease;
  }

  .row.focused .switch {
    background: rgba(120, 120, 128, 0.32);
  }

  .switch.on,
  .row.focused .switch.on {
    background: var(--on);
  }

  .row.unavailable .switch {
    opacity: 0.4;
  }

  .knob {
    position: absolute;
    top: 0.05rem;
    left: 0.05rem;
    width: 0.43rem;
    height: 0.43rem;
    border-radius: 999px;
    background: #fff;
    box-shadow: 0 0.03rem 0.1rem rgba(0, 0, 0, 0.3);
    transition: transform 0.2s var(--ease);
  }

  .switch.on .knob {
    transform: translateX(0.33rem);
  }

  .note {
    margin: 0.33rem 0.07rem 0;
    font-size: 0.23rem;
    color: var(--text-tertiary);
  }
</style>
