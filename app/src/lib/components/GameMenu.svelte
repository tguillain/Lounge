<script lang="ts" module>
  export type MenuItem = { id: string; label: string; value?: string; run: () => void };
</script>

<script lang="ts">
  import Hints, { type HintAction } from "./Hints.svelte";
  import type { InputMode } from "$lib/input/gamepad-mapping";

  type Props = {
    title: string;
    items: MenuItem[];
    focusedIndex: number;
    mode: InputMode;
    note?: string | null;
    onFocus: (index: number) => void;
    onClose: () => void;
    onHint: (action: HintAction) => void;
  };

  let { title, items, focusedIndex, mode, note = null, onFocus, onClose, onHint }: Props = $props();

  const buttons: HTMLButtonElement[] = [];

  $effect(() => {
    buttons[focusedIndex]?.scrollIntoView({ block: "nearest" });
  });
</script>

<div class="backdrop" role="presentation" onclick={onClose}></div>
<div class="sheet surface" role="menu" aria-label={title}>
  <p class="title">{title}</p>
  <div class="list">
    {#each items as item, index (item.id)}
      <button
        type="button"
        role="menuitem"
        bind:this={buttons[index]}
        class:focused={index === focusedIndex}
        onpointerenter={() => onFocus(index)}
        onclick={item.run}
      >
        <span>{item.label}</span>
        {#if item.value}
          <span class="value">{item.value}</span>
        {/if}
      </button>
    {/each}
  </div>
  {#if note}
    <p class="note">{note}</p>
  {/if}
  <div class="hints">
    <Hints
      {mode}
      onPress={onHint}
      hints={[
        { action: "confirm", label: "Select" },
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
    width: 6.93rem;
    max-height: calc(100vh - 0.8rem);
    padding: 0.33rem;
    display: flex;
    flex-direction: column;
    gap: 0.1rem;
    transform: translate(-50%, -50%);
    animation: rise 0.22s var(--ease);
  }

  .title {
    margin: 0 0.07rem 0.17rem;
    font-size: 0.25rem;
    font-weight: 600;
    color: var(--text-tertiary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .list {
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 0.1rem;
    scrollbar-width: none;
  }

  button {
    flex: none;
    height: 0.86rem;
    padding: 0 0.26rem;
    border: 0;
    border-radius: 0.23rem;
    background: transparent;
    font-size: 0.26rem;
    font-weight: 500;
    text-align: left;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.26rem;
    cursor: pointer;
    transition:
      background 0.15s ease,
      color 0.15s ease;
  }

  button.focused {
    background: var(--text);
    color: var(--bg);
    font-weight: 600;
  }

  .value {
    font-size: 0.25rem;
    color: var(--text-tertiary);
  }

  button.focused .value {
    color: rgba(10, 10, 12, 0.6);
  }

  .note {
    margin: 0.13rem 0.07rem 0;
    font-size: 0.23rem;
    line-height: 1.4;
    color: var(--text-tertiary);
  }

  .hints {
    margin-top: 0.2rem;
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
