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
  const highlights = $derived(sessionHighlights(achievements, startedAt, achievements.length));
  const showingSession = $derived(highlights.unlockedThisSession.length > 0);
  const rows = $derived(showingSession ? highlights.unlockedThisSession : highlights.upNext);
  const first = $derived(rows[0] ?? null);
</script>

<section class="block" aria-label="Achievements">
  <div class="title">
    <span>Achievements</span>
    <small>{unlocked} of {total}</small>
  </div>
  <span class="track" aria-hidden="true"><span style:width="{total > 0 ? (unlocked / total) * 100 : 0}%"></span></span>
  {#if first}
    <div class="row">
      <span class="icon" class:locked={first.unlockedAt === null} aria-hidden="true">
        {#if first.icon && !brokenIcons.has(first.icon)}
          <img src={first.icon} alt="" onerror={() => first.icon && brokenIcons.add(first.icon)} />
        {:else}
          <Icon name="trophy" size={20} />
        {/if}
      </span>
      <span class="text">
        <span class="name ellipsis">{first.name}</span>
        {#if first.description}
          <small class="ellipsis">{first.description}</small>
        {/if}
      </span>
      {#if showingSession}
        <small class="new">{rows.length > 1 ? `${rows.length} this session` : "This session"}</small>
      {:else if first.rarity !== null}
        <small>{rarityPercent(first.rarity)}</small>
      {/if}
    </div>
  {/if}
</section>

<style>
  .track {
    height: 0.06rem;
    margin: 0 0.06rem;
    border-radius: 0.03rem;
    background: rgba(255, 255, 255, 0.16);
  }

  .track span {
    display: block;
    height: 100%;
    border-radius: 0.03rem;
    background: var(--text);
  }

  .row {
    padding-right: 0.06rem;
    display: flex;
    align-items: center;
    gap: 0.12rem;
  }

  .icon {
    flex: none;
    width: 0.48rem;
    height: 0.48rem;
    border-radius: 0.16rem;
    background: var(--glass);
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

  .name {
    font-size: 0.15rem;
    font-weight: 700;
  }

  .row .new {
    color: var(--live-text);
  }
</style>
