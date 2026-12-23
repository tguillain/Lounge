<script lang="ts">
  import PadKey from "./PadKey.svelte";
  import { imageUrl } from "$lib/api";
  import { downloadLabel } from "$lib/downloads";
  import { lastPlayedLabel, sizeLabel, storeLabel } from "$lib/format";
  import type { InputMode } from "$lib/input/gamepad-mapping";
  import type { AchievementsResult, Game } from "$lib/types";

  type Props = {
    game: Game;
    running: boolean;
    now: Date;
    error: string | null;
    achievements: AchievementsResult | null;
    mode: InputMode;
    /** The controller is on the button: it shows the key that presses it. */
    keyed: boolean;
    isBroken: (url: string) => boolean;
    onBroken: (url: string) => void;
    onPrimary: () => void;
    onAchievements: () => void;
  };

  let { game, running, now, error, achievements, mode, keyed, isBroken, onBroken, onPrimary, onAchievements }: Props = $props();

  const logo = $derived(imageUrl(game.images.logo));
  const logoUrl = $derived(logo && !isBroken(logo) ? logo : null);
  const lastPlayed = $derived(lastPlayedLabel(game.lastPlayed, now.getTime() / 1000));
  const size = $derived(sizeLabel(game.sizeOnDisk));
</script>

<section class="hero" aria-label="Selected game">
  <div class="title-slot">
    {#key game.id}
      {#if logoUrl}
        <img class="logo" class:light={game.images.logoIsDark} src={logoUrl} alt={game.name} onerror={() => onBroken(logoUrl)} />
      {:else}
        <h1>{game.name}</h1>
      {/if}
    {/key}
  </div>
  <div class="meta">
    <span class="pill">{storeLabel(game.store)}</span>
    {#if running}
      <span class="live"><span class="live-dot"></span>Now playing</span>
    {:else if game.download}
      <span class="downloading">{downloadLabel(game.download)}</span>
    {:else if lastPlayed}
      <span>Last played {lastPlayed}</span>
    {:else}
      <span>Never played</span>
    {/if}
    {#if size}
      <span class="dot" aria-hidden="true">·</span>
      <span>{size}</span>
    {/if}
    {#if achievements?.status === "ready"}
      <span class="dot" aria-hidden="true">·</span>
      <button
        type="button"
        class="trophies"
        class:complete={achievements.unlocked === achievements.total}
        aria-label="{achievements.unlocked} of {achievements.total} achievements"
        onclick={onAchievements}
      >
        <svg aria-hidden="true" width="0.15rem" height="0.15rem" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 21h8M12 17v4M7 4h10v5a5 5 0 0 1-10 0z" /><path d="M17 5h3v2a3 3 0 0 1-3 3M7 5H4v2a3 3 0 0 0 3 3" /></svg>
        {achievements.unlocked}/{achievements.total}
      </button>
    {/if}
  </div>
  <div class="actions">
    <button type="button" class="primary" tabindex="-1" onclick={onPrimary}>
      {#if keyed}
        <PadKey {mode} />
      {:else if running}
        <svg aria-hidden="true" width="0.18rem" height="0.18rem" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14M13 6l6 6-6 6" /></svg>
      {:else}
        <svg aria-hidden="true" width="0.18rem" height="0.18rem" viewBox="0 0 24 24"><path d="M6 3.8v16.4a1 1 0 0 0 1.5.9l13.2-8.2a1 1 0 0 0 0-1.8L7.5 2.9A1 1 0 0 0 6 3.8z" fill="currentColor" /></svg>
      {/if}
      {running ? "Back to game" : "Play"}
    </button>
  </div>
  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}
</section>

<style>
  .hero {
    flex: 0 1 6.4rem;
    min-width: 0;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 0.2rem;
  }

  .title-slot {
    height: 1.8rem;
    display: flex;
    align-items: flex-end;
  }

  .logo {
    max-width: 5.2rem;
    max-height: 100%;
    object-fit: contain;
    object-position: left bottom;
    filter: drop-shadow(0 0.06rem 0.3rem rgba(0, 0, 0, 0.45));
    animation: fade-in 0.4s var(--ease);
  }

  .logo.light {
    filter: brightness(0) invert(1) drop-shadow(0 0.06rem 0.3rem rgba(0, 0, 0, 0.45));
  }

  h1 {
    margin: 0;
    font-size: 0.64rem;
    line-height: 1.05;
    font-weight: 700;
    letter-spacing: -0.035em;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    animation: fade-in 0.4s var(--ease);
  }

  .meta {
    display: flex;
    align-items: center;
    gap: 0.12rem;
    font-size: 0.16rem;
    color: #d1d1d6;
  }

  .pill {
    padding: 0.05rem 0.12rem;
    border-radius: 9.99rem;
    background: var(--glass);
    border: 0.01rem solid var(--glass-border);
    font-size: 0.13rem;
    font-weight: 600;
    color: var(--text);
  }

  .dot {
    color: var(--line);
  }

  .trophies {
    padding: 0;
    border: 0;
    background: none;
    display: flex;
    align-items: center;
    gap: 0.06rem;
    font-size: inherit;
    color: inherit;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
    animation: fade-in 0.3s var(--ease);
  }

  .trophies.complete {
    color: #ffd60a;
    font-weight: 600;
  }

  .downloading {
    font-weight: 600;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }

  .live {
    display: flex;
    align-items: center;
    gap: 0.08rem;
    font-weight: 600;
    color: var(--live-text);
  }

  .live-dot {
    width: 0.08rem;
    height: 0.08rem;
    border-radius: 9.99rem;
    background: var(--live);
    box-shadow: 0 0 0 0.04rem rgba(48, 209, 88, 0.25);
  }

  .actions {
    display: flex;
    gap: 0.14rem;
    margin-top: 0.12rem;
  }

  .primary {
    height: 0.58rem;
    padding: 0 0.28rem;
    line-height: 1;
    border: 0;
    border-radius: 9.99rem;
    background: var(--text);
    color: var(--bg);
    font-size: 0.18rem;
    font-weight: 600;
    display: flex;
    align-items: center;
    gap: 0.1rem;
    cursor: pointer;
    box-shadow: 0 0.1rem 0.3rem rgba(0, 0, 0, 0.35);
  }

  .error {
    margin: 0;
    font-size: 0.15rem;
    color: #ff8a80;
  }

  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }
</style>
