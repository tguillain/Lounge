<script lang="ts">
  import { imageUrl } from "$lib/api";
  import { downloadLabel } from "$lib/downloads";
  import { lastPlayedLabel, storeLabel } from "$lib/format";
  import type { AchievementsResult, Game } from "$lib/types";

  type Props = {
    game: Game;
    running: boolean;
    now: Date;
    error: string | null;
    achievements: AchievementsResult | null;
    isBroken: (url: string) => boolean;
    onBroken: (url: string) => void;
    onAchievements: () => void;
  };

  let { game, running, now, error, achievements, isBroken, onBroken, onAchievements }: Props = $props();

  const logo = $derived(imageUrl(game.images.logo));
  const logoUrl = $derived(logo && !isBroken(logo) ? logo : null);
  const lastPlayed = $derived(lastPlayedLabel(game.lastPlayed, now.getTime() / 1000));
</script>

<section class="hero" aria-label="Selected game">
  {#key game.id}
    {#if logoUrl}
      <img class="logo" class:light={game.images.logoIsDark} src={logoUrl} alt={game.name} onerror={() => onBroken(logoUrl)} />
    {:else}
      <h1>{game.name}</h1>
    {/if}
  {/key}
  <p class="meta">
    <span>{storeLabel(game.store)}</span>
    <span class="dot" aria-hidden="true">·</span>
    {#if running}
      <span>Now playing</span>
    {:else}
      {#if game.download}
        <span>{downloadLabel(game.download)}</span>
        {#if lastPlayed}
          <span class="dot" aria-hidden="true">·</span>
        {/if}
      {/if}
      {#if lastPlayed}
        <span>Last played {lastPlayed}</span>
      {:else if !game.download}
        <span>Never played</span>
      {/if}
    {/if}
    {#if achievements?.status === "ready"}
      <span class="dot" aria-hidden="true">·</span>
      <button type="button" class="trophies" tabindex="-1" onclick={onAchievements}>
        {achievements.unlocked} of {achievements.total} achievements
      </button>
    {/if}
  </p>
  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}
</section>

<style>
  .hero {
    position: absolute;
    left: var(--gutter);
    bottom: 4.88rem;
    width: 11rem;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.3rem;
  }

  .logo {
    width: 6rem;
    max-height: 2.2rem;
    object-fit: contain;
    object-position: left bottom;
    filter: drop-shadow(0 0.04rem 0.24rem rgba(0, 0, 0, 0.45));
    animation: fade-in 0.28s var(--ease);
  }

  .logo.light {
    filter: brightness(0) invert(1) drop-shadow(0 0.04rem 0.24rem rgba(0, 0, 0, 0.45));
  }

  h1 {
    margin: 0;
    font-size: 0.76rem;
    line-height: 0.92rem;
    font-weight: 700;
    letter-spacing: -0.025em;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    animation: fade-in 0.28s var(--ease);
  }

  .meta {
    margin: 0;
    display: flex;
    gap: 0.14rem;
    font-size: 0.29rem;
    line-height: 0.36rem;
    font-weight: 500;
    color: var(--text-strong);
    white-space: nowrap;
  }

  .dot {
    color: var(--text-dim);
  }

  .trophies {
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    line-height: inherit;
    color: inherit;
    cursor: pointer;
  }

  .error {
    position: absolute;
    top: calc(100% + 0.03rem);
    margin: 0;
    font-size: 0.25rem;
    line-height: 0.3rem;
    color: var(--danger);
    white-space: nowrap;
  }

  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }
</style>
