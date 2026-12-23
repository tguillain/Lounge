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
                  <svg aria-hidden="true" width="0.14rem" height="0.14rem" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M7 17L17 7M8 7h9v9" /></svg>
                {:else if row.kind === "path" || (!row.danger && !row.inert)}
                  <svg aria-hidden="true" width="0.14rem" height="0.14rem" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M9 6l6 6-6 6" /></svg>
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
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 0.12rem;
    margin-top: 0.36rem;
    width: 100%;
    max-width: 7.6rem;
    align-self: center;
  }

  h1 {
    margin: 0;
    font-size: 0.44rem;
    font-weight: 700;
    letter-spacing: -0.03em;
  }

  .scroller {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    margin: 0 -0.16rem;
    padding: 0.08rem 0.16rem 0.48rem;
    scrollbar-width: none;
  }

  .scroller::-webkit-scrollbar {
    display: none;
  }

  h2 {
    margin: 0.28rem 0.04rem 0.1rem;
    font-size: 0.14rem;
    font-weight: 600;
    color: var(--text-tertiary);
  }

  .group {
    border-radius: 0.18rem;
    background: rgba(255, 255, 255, 0.06);
    border: 0.01rem solid rgba(255, 255, 255, 0.08);
    overflow: hidden;
  }

  .row {
    width: 100%;
    min-height: 0.72rem;
    padding: 0.14rem 0.2rem;
    border: 0;
    background: transparent;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.24rem;
    text-align: left;
    cursor: pointer;
    scroll-margin: 0.24rem;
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
    gap: 0.03rem;
    min-width: 0;
  }

  .label {
    font-size: 0.17rem;
    font-weight: 500;
  }

  .description {
    font-size: 0.13rem;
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
    color: var(--live);
    font-weight: 600;
  }

  .row.highlight.focused .value {
    color: #1f8a3c;
  }

  .value {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    gap: 0.06rem;
    font-size: 0.15rem;
    color: var(--text-tertiary);
  }

  .row.focused .value {
    color: rgba(10, 10, 12, 0.6);
  }

  .switch {
    flex-shrink: 0;
    position: relative;
    width: 0.52rem;
    height: 0.32rem;
    border-radius: 9.99rem;
    background: rgba(120, 120, 128, 0.36);
    transition: background 0.2s ease;
  }

  .row.focused .switch {
    background: rgba(120, 120, 128, 0.32);
  }

  .switch.on,
  .row.focused .switch.on {
    background: var(--live);
  }

  .row.unavailable .switch {
    opacity: 0.4;
  }

  .knob {
    position: absolute;
    top: 0.03rem;
    left: 0.03rem;
    width: 0.26rem;
    height: 0.26rem;
    border-radius: 9.99rem;
    background: #fff;
    box-shadow: 0 0.02rem 0.06rem rgba(0, 0, 0, 0.3);
    transition: transform 0.2s var(--ease);
  }

  .switch.on .knob {
    transform: translateX(0.2rem);
  }

  .note {
    margin: 0.2rem 0.04rem 0;
    font-size: 0.14rem;
    color: var(--text-tertiary);
  }
</style>
