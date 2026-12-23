<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import { rarityPercent, sessionHighlights } from "$lib/achievements";
  import Icon from "./Icon.svelte";
  import type { Achievement } from "$lib/types";

  type Props = {
    unlocked: number;
    total: number;
    achievements: Achievement[];
    startedAt: number;
  };

  let { unlocked, total, achievements, startedAt }: Props = $props();

  const brokenIcons = new SvelteSet<string>();
  const highlights = $derived(sessionHighlights(achievements, startedAt));
  const showingSession = $derived(highlights.unlockedThisSession.length > 0);
  const rows = $derived(showingSession ? highlights.unlockedThisSession : highlights.upNext);
  const first = $derived(rows[0] ?? null);
</script>

<section aria-label="Achievements">
  <div class="head">
    <span class="title">
      {#if showingSession}
        Unlocked this session
      {:else if highlights.upNext.length > 0}
        Closest to unlock
      {:else if unlocked === total}
        All unlocked
      {:else}
        Achievements
      {/if}
    </span>
    <span class="count">{unlocked} of {total}</span>
  </div>

  {#if first}
    <div class="row">
      <span class="icon" class:locked={first.unlockedAt === null} aria-hidden="true">
        {#if first.icon && !brokenIcons.has(first.icon)}
          <img src={first.icon} alt="" onerror={() => first.icon && brokenIcons.add(first.icon)} />
        {:else}
          <Icon name="trophy" size={32} />
        {/if}
      </span>
      <span class="text">
        <span class="name">{first.name}</span>
        {#if first.description}
          <span class="description">{first.description}</span>
        {/if}
      </span>
      {#if rows.length > 1 && showingSession}
        <span class="more">+{rows.length - 1}</span>
      {:else if !showingSession && first.rarity !== null}
        <span class="more">{rarityPercent(first.rarity)}</span>
      {/if}
    </div>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }

  .head,
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.2rem;
  }

  .title {
    font-size: 0.25rem;
    line-height: 0.32rem;
    font-weight: 600;
  }

  .count,
  .more {
    font-size: 0.25rem;
    font-weight: 500;
    color: var(--text-strong);
    font-variant-numeric: tabular-nums;
  }

  .icon {
    flex: none;
    width: 0.76rem;
    height: 0.76rem;
    border-radius: 0.14rem;
    background: var(--fill-soft);
    display: grid;
    place-items: center;
    overflow: hidden;
  }

  .icon img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .icon.locked img {
    filter: grayscale(1);
    opacity: 0.6;
  }

  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .name,
  .description {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .name {
    font-size: 0.29rem;
    line-height: 0.36rem;
    font-weight: 600;
  }

  .description {
    font-size: 0.25rem;
    line-height: 0.32rem;
    font-weight: 500;
    color: var(--text-strong);
  }
</style>
