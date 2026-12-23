<script lang="ts">
  import { imageUrl } from "$lib/api";
  import Avatar from "./Avatar.svelte";
  import Icon, { type IconName } from "./Icon.svelte";
  import { downloadLabel } from "$lib/downloads";
  import { lastPlayedLabel, playTimeValue, sizeLabel, storeLabel } from "$lib/format";
  import { aboutParts, installProgress, libraryFolder, picturesOf, type DetailAction, type DetailSpot } from "$lib/game-detail";
  import { durationLabel, recentMinutes, sessionMinutes, sessionsOf, weekTotals } from "$lib/stats";
  import type { AchievementsResult, DetailsResult, Friend, Game, PlaySession } from "$lib/types";

  type Props = {
    game: Game;
    details: DetailsResult;
    achievements: AchievementsResult | null;
    friends: Friend[];
    sessions: PlaySession[] | null;
    running: boolean;
    now: Date;
    error: string | null;
    actions: DetailAction[];
    spot: DetailSpot | null;
    isBroken: (url: string) => boolean;
    onBroken: (url: string) => void;
    onFocus: (spot: DetailSpot) => void;
    onAction: (action: DetailAction) => void;
    onOpenPicture: (index: number) => void;
  };

  /** Past this, a name takes two lines at a smaller size. */
  const LONG_NAME = 24;

  let {
    game,
    details,
    achievements,
    friends,
    sessions,
    running,
    now,
    error,
    actions,
    spot,
    isBroken,
    onBroken,
    onFocus,
    onAction,
    onOpenPicture,
  }: Props = $props();

  const logo = $derived(imageUrl(game.images.logo));
  const logoUrl = $derived(logo && !isBroken(logo) ? logo : null);
  const ready = $derived(details.status === "ready" ? details : null);
  const store = $derived(ready?.store ?? null);
  const about = $derived.by(() => {
    const parts = aboutParts(store);
    const line = parts.length > 0 ? parts : [storeLabel(game.store)];
    return [...(running ? ["Now playing"] : []), ...line, ...(game.hidden ? ["Hidden from Home"] : [])];
  });
  const installing = $derived(game.download && game.download.kind !== "update" ? game.download : null);
  const progress = $derived(installing ? installProgress(installing) : null);
  const gallery = $derived(picturesOf(ready));
  const lastPlayed = $derived(lastPlayedLabel(game.lastPlayed, now.getTime() / 1000));
  const playTime = $derived(playTimeValue(game.playTime));
  const size = $derived(sizeLabel(game.sizeOnDisk));
  const folder = $derived(libraryFolder(ready?.installDir ?? null));
  const trophies = $derived(achievements?.status === "ready" ? achievements : null);
  const history = $derived(sessions ?? []);
  const played = $derived(sessionsOf(game.id, history));
  const recent = $derived(recentMinutes(game, history, now));
  const weeks = $derived(weekTotals(history, now, 12, game.id));
  const busiestWeek = $derived(Math.max(60, ...weeks.map((week) => week.minutes)));
  const longest = $derived(Math.max(0, ...played.map(sessionMinutes)));
  const lastSession = $derived(played[0] ?? null);

  const pictureButtons: HTMLButtonElement[] = [];

  $effect(() => {
    if (spot?.row === "pictures") {
      pictureButtons[spot.index]?.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "smooth" });
    }
  });

  const isFocused = (row: DetailSpot["row"], index: number) => spot?.row === row && spot.index === index;

  const actionLabel = (action: DetailAction): string => {
    switch (action) {
      case "play":
        if (running) {
          return "Back to Game";
        }
        if (!game.installed) {
          return game.store === "switch" ? "Convert" : "Install";
        }
        return "Play";
      case "else":
        return "Play Something Else";
      case "settings":
        return "Settings";
      case "players":
        return "Players";
      case "achievements":
        return trophies ? `${trophies.unlocked} of ${trophies.total}` : "Achievements";
      case "folder":
        return "Game Folder";
      case "options":
        return "More";
    }
  };

  const actionIcon = (action: DetailAction): IconName | null => {
    switch (action) {
      case "play":
        return !game.installed ? "download" : "play";
      case "achievements":
        return "trophy";
      case "settings":
        return "sliders";
      case "players":
        return "players";
      case "folder":
        return "folder";
      case "options":
        return "more";
      case "else":
        return null;
    }
  };
</script>

<section class="detail" class:installing={installing !== null} aria-label="{game.name} details">
  <div class="intro">
    <div class="title">
      {#if logoUrl}
        <img class="logo" class:light={game.images.logoIsDark} src={logoUrl} alt={game.name} onerror={() => onBroken(logoUrl)} />
      {:else}
        <h1 class:long={game.name.length > LONG_NAME}>{game.name}</h1>
      {/if}
    </div>

    <p class="about">
      {#each about as part, index (index)}
        {#if index > 0}
          <span class="dot" aria-hidden="true">·</span>
        {/if}
        <span>{part}</span>
      {/each}
      {#if game.download?.kind === "update"}
        <span class="dot" aria-hidden="true">·</span>
        <span>{downloadLabel(game.download)}</span>
      {/if}
    </p>

    {#if store?.description}
      <p class="description">{store.description}</p>
    {:else if details.status === "loading" && game.store === "steam"}
      <p class="description loading">Loading the store page…</p>
    {/if}

    <div class="actions">
      {#each actions as action, index (action)}
        {@const icon = actionIcon(action)}
        <button
          type="button"
          class="btn"
          class:wide={action === "play" || action === "else"}
          class:focused={isFocused("actions", index)}
          onpointerenter={() => onFocus({ row: "actions", index })}
          onclick={() => onAction(action)}
        >
          {#if icon}
            <Icon name={icon} size={icon === "play" ? 30 : 32} />
          {/if}
          {actionLabel(action)}
        </button>
      {/each}
    </div>
    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}
  </div>

  {#if installing && progress}
    <section class="install" aria-label="Installation">
      <div class="install-line">
        <span class="install-title">{progress.title}</span>
        <span class="install-note">{progress.note}</span>
      </div>
      <div
        class="track"
        role="progressbar"
        aria-label="Installing {game.name}"
        aria-valuemin="0"
        aria-valuemax="100"
        aria-valuenow={installing.percent ?? undefined}
      >
        <div class="bar" style:width="{installing.percent ?? 0}%"></div>
      </div>
    </section>
  {:else}
    <section class="stats" aria-label="About this game">
      <div class="stat">
        <div class="stat-text">
          <span class="stat-label">Play time</span>
          <span class="stat-value">{playTime ?? (game.playTime === 0 ? "Not played yet" : "—")}</span>
          {#if recent > 0}
            <span class="stat-note">{durationLabel(recent)} in the last 2 weeks</span>
          {/if}
        </div>
        {#if played.length > 0}
          <div class="spark" role="img" aria-label="Your play time on {game.name} per week, over the last 12 weeks">
            {#each weeks as week, index (index)}
              <span
                class:current={week.current}
                style:height="{week.minutes === 0 ? 0.04 : Math.max(0.08, (week.minutes / busiestWeek) * 0.52)}rem"
              ></span>
            {/each}
          </div>
        {/if}
      </div>
      <div class="stat">
        <div class="stat-text">
          <span class="stat-label">Last played</span>
          <span class="stat-value">{running ? "Right now" : (lastPlayed ?? (game.playTime === null ? "—" : "Never"))}</span>
          {#if lastSession && !running}
            <span class="stat-note">Last session {durationLabel(sessionMinutes(lastSession))}</span>
          {/if}
          {#if lastSession && longest > sessionMinutes(lastSession)}
            <span class="stat-note">Longest {durationLabel(longest)}</span>
          {/if}
        </div>
      </div>
      <div class="stat">
        <div class="stat-text">
          <span class="stat-label">Friends playing</span>
          <span class="stat-value" title={friends.map((friend) => friend.name).join(", ")}>
            {friends.length === 0 ? "None" : friends.length === 1 ? friends[0].name : `${friends[0].name} +${friends.length - 1}`}
          </span>
          {#if friends.length > 0}
            <span class="stat-note">Playing now</span>
          {/if}
        </div>
        {#if friends.length > 0}
          <Avatar friend={friends[0]} size={72} />
        {/if}
      </div>
      <div class="stat">
        <div class="stat-text">
          <span class="stat-label">Storage</span>
          <span class="stat-value">{game.installed ? (size ?? "—") : "Not installed"}</span>
          {#if folder && game.installed}
            <span class="stat-note" title={ready?.installDir ?? undefined}>{folder}</span>
          {/if}
        </div>
      </div>
    </section>

    <!-- Kept when empty, so the statistics stay where they are. -->
    <section class="pictures" aria-label={gallery?.title}>
        {#each gallery?.pictures ?? [] as picture, index (picture.full)}
          {@const thumb = imageUrl(picture.thumbnail)}
          {@const shown = thumb && !isBroken(thumb) ? thumb : null}
          {@const focused = isFocused("pictures", index)}
          <button
            type="button"
            class="picture"
            class:focused
            aria-label="Open screenshot {index + 1} of {gallery?.pictures.length}"
            bind:this={pictureButtons[index]}
            onpointerenter={() => onFocus({ row: "pictures", index })}
            onclick={() => onOpenPicture(index)}
          >
            {#if focused && shown}
              <span class="lit" aria-hidden="true" style:background-image={`url("${shown}")`}></span>
            {/if}
            <span class="art">
              {#if shown}
                <img src={shown} alt="" loading="lazy" decoding="async" onerror={() => onBroken(shown)} />
              {/if}
            </span>
          </button>
        {/each}
    </section>
  {/if}
</section>

<style>
  /* One column from the title to the screenshots: nothing has a place of its own to collide with. */
  .detail {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    padding: 1.24rem 0 0.64rem;
    pointer-events: none;
  }

  .intro,
  .stats,
  .pictures,
  .install {
    pointer-events: auto;
  }

  .intro {
    flex: none;
    margin-left: var(--gutter);
    width: 11rem;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    animation: rise 0.3s var(--ease);
  }

  /* Sits under the top bar. A logo of any shape, or a two-line name, stands on the same baseline. */
  .title {
    min-height: 1.3rem;
    display: flex;
    align-items: flex-end;
  }

  .logo {
    width: 7.6rem;
    max-height: 1.3rem;
    object-fit: contain;
    object-position: left bottom;
    filter: drop-shadow(0 0.04rem 0.24rem rgba(0, 0, 0, 0.45));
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
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  h1.long {
    font-size: 0.54rem;
    line-height: 0.64rem;
  }

  .about {
    margin: 0.3rem 0 0;
    display: flex;
    gap: 0.14rem;
    line-height: 0.36rem;
    font-weight: 500;
    color: var(--text-strong);
    white-space: nowrap;
  }

  .dot {
    color: var(--text-dim);
  }

  .description {
    width: 9rem;
    margin: 0.16rem 0 0;
    line-height: 0.4rem;
    text-wrap: pretty;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .description.loading {
    color: var(--text-secondary);
  }

  .actions {
    margin-top: 0.36rem;
    display: flex;
    gap: 0.24rem;
  }

  /* With no statistics to make room for, the title keeps the design's full height:
     a 430×219 logo from 190 to 409, and the buttons at 618. */
  .installing .title {
    min-height: 2.85rem;
  }

  .installing .logo {
    max-height: 2.19rem;
  }

  .installing .about {
    margin-top: 0.37rem;
  }

  .installing .description {
    min-height: 0.8rem;
  }

  .installing .actions {
    margin-top: 0.4rem;
  }

  .wide {
    padding: 0 0.44rem;
  }

  .error {
    margin: 0.12rem 0 0;
    font-size: 0.25rem;
    color: var(--danger);
  }

  .stats {
    flex: none;
    height: 1.14rem;
    margin: auto var(--gutter) 0;
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }

  .stat {
    min-width: 0;
    padding: 0 0.4rem;
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 0.16rem;
  }

  .stat:first-child {
    padding-left: 0;
  }

  .stat + .stat {
    box-shadow: inset 0.01rem 0 0 var(--line);
  }

  .stat-text {
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-self: flex-start;
    gap: 0.04rem;
    white-space: nowrap;
  }

  .stat-label,
  .stat-note {
    font-size: 0.23rem;
    line-height: 0.3rem;
    font-weight: 500;
    color: rgba(255, 255, 255, 0.8);
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .stat-value {
    font-size: 0.38rem;
    line-height: 0.46rem;
    font-weight: 600;
    letter-spacing: -0.01em;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .stat :global(.avatar) {
    align-self: flex-end;
    margin-bottom: 0.02rem;
  }

  .spark {
    flex: none;
    width: 1.04rem;
    height: 0.56rem;
    margin-bottom: 0.07rem;
    display: flex;
    align-items: flex-end;
    gap: 0.04rem;
  }

  .spark span {
    flex: 1;
    border-radius: 0.02rem;
    background: rgba(255, 255, 255, 0.42);
  }

  .spark span.current {
    background: #fff;
  }

  /* Room around the row for the light of the focused screenshot. */
  .pictures {
    flex: none;
    height: 3.4rem;
    margin-top: -0.32rem;
    padding: 0.8rem var(--gutter);
    display: flex;
    gap: 0.4rem;
    overflow-x: auto;
    scroll-padding: 0 var(--gutter);
    scrollbar-width: none;
  }

  .pictures::-webkit-scrollbar {
    display: none;
  }

  .picture {
    position: relative;
    flex: 0 0 3.2rem;
    height: 1.8rem;
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }

  .picture:focus-visible {
    outline: none;
  }

  .lit,
  .art {
    position: absolute;
    inset: 0;
  }

  .lit {
    z-index: 0;
    background-size: cover;
    filter: blur(0.4rem) saturate(1.5);
    transform: scale(1.22);
  }

  .art {
    z-index: 1;
    border-radius: 0.16rem;
    overflow: hidden;
    background: var(--fill-soft);
    transition:
      transform 0.28s var(--ease),
      box-shadow 0.28s ease;
  }

  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: brightness(0.82);
  }

  .focused .art {
    z-index: 2;
    transform: scale(1.1);
    box-shadow:
      var(--ring),
      var(--lift);
  }

  .focused .art img {
    filter: none;
  }

  .install {
    flex: none;
    margin: auto var(--gutter) 1.22rem;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }

  .install-line {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }

  .install-title {
    font-size: 0.48rem;
    line-height: 0.56rem;
    font-weight: 600;
    letter-spacing: -0.01em;
    font-variant-numeric: tabular-nums;
  }

  .install-note {
    font-size: 0.25rem;
    font-weight: 500;
    color: rgba(255, 255, 255, 0.84);
  }

  .track {
    height: 0.12rem;
    border-radius: 0.06rem;
    background: var(--line);
    overflow: hidden;
  }

  .bar {
    height: 100%;
    border-radius: 0.06rem;
    background: #fff;
    transition: width 0.6s var(--ease);
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(0.24rem);
    }
  }
</style>
