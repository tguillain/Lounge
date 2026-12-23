<script lang="ts">
  import type { QuickItem } from "$lib/quick-menu";
  import Icon, { type IconName } from "./Icon.svelte";

  type Props = {
    items: QuickItem[];
    focused: QuickItem | null;
    busy?: boolean;
    onFocus: (item: QuickItem) => void;
    onActivate: (item: QuickItem) => void;
  };

  let { items, focused, busy = false, onFocus, onActivate }: Props = $props();

  const BUTTONS: Partial<Record<QuickItem, { label: string; icon: IconName }>> = {
    settings: { label: "Settings", icon: "settings" },
    "quit-lounge": { label: "Quit Lounge", icon: "close" },
    sleep: { label: "Sleep", icon: "moon" },
    restart: { label: "Restart", icon: "restart" },
    "shut-down": { label: "Shut down", icon: "power" },
  };
</script>

<div class="block power">
  {#each items as item (item)}
    {@const button = BUTTONS[item]}
    {#if button}
      <button
        type="button"
        class:off={item === "shut-down"}
        class:focused={focused === item}
        disabled={busy}
        onpointerenter={() => onFocus(item)}
        onclick={() => onActivate(item)}
      >
        <Icon name={button.icon} size={22} />
        {button.label}
      </button>
    {/if}
  {/each}
</div>

<style>
  /* Margin 6 instead of 12, so the buttons are 22. */
  .block.power {
    margin-top: auto;
    flex-direction: row;
    gap: 0;
    padding: 0.06rem;
  }

  .block.power button {
    flex: 1 1 0;
    height: 0.72rem;
    padding: 0;
    border-radius: 0.22rem;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.08rem;
    font-size: 0.13rem;
    font-weight: 500;
    white-space: nowrap;
  }

  .block.power .off {
    color: #ff8a80;
  }

  .block.power .focused {
    background: var(--text);
    color: var(--bg);
    box-shadow: none;
  }
</style>
