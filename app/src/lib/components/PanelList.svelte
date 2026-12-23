<script lang="ts" module>
  import type { IconName } from "./Icon.svelte";

  export type MenuItem = { id: string; label: string; icon?: IconName; value?: string; run: () => void };
</script>

<script lang="ts">
  import Icon from "./Icon.svelte";

  type Props = {
    title?: string;
    note?: string | null;
    items: MenuItem[];
    focusedIndex: number;
    busy?: boolean;
    onFocus: (index: number) => void;
  };

  let { title, note = null, items, focusedIndex, busy = false, onFocus }: Props = $props();

  let list = $state<HTMLElement>();

  $effect(() => {
    list?.children[focusedIndex]?.scrollIntoView({ block: "nearest" });
  });
</script>

<section class="block" aria-label={title}>
  {#if title}
    <span class="title">{title}</span>
  {/if}
  {#if note}
    <p class="note">{note}</p>
  {/if}
  <div class="list" role="menu" aria-label={title ?? "Options"} bind:this={list}>
    {#each items as item, index (item.id)}
      <button type="button" role="menuitem" class:on={index === focusedIndex} disabled={busy} onpointerenter={() => onFocus(index)} onclick={item.run}>
        {#if item.icon}
          <Icon name={item.icon} size={20} />
        {/if}
        <span class="ellipsis">{item.label}</span>
        {#if item.value}
          <small>{item.value}</small>
        {/if}
      </button>
    {/each}
  </div>
</section>

<style>
  .block {
    flex: 0 1 auto !important;
    min-height: 0;
  }
</style>
