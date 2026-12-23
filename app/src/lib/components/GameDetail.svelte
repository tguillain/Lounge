<script lang="ts">
  import PadKey from "./PadKey.svelte";
  import { imageUrl } from "$lib/api";
  import { downloadLabel } from "$lib/downloads";
  import { lastPlayedLabel, placeholderArt, playTimeValue, sizeLabel, storeLabel } from "$lib/format";
  import { creditsLine, genresLine, installProgress, libraryFolder, picturesOf, type DetailAction, type DetailSpot } from "$lib/game-detail";
  import type { InputMode } from "$lib/input/gamepad-mapping";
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
    mode: InputMode;
    isBroken: (url: string) => boolean;
    onBroken: (url: string) => void;
    onFocus: (spot: DetailSpot) => void;
    onAction: (action: DetailAction) => void;
    onOpenPicture: (index: number) => void;
  };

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
    mode,
    isBroken,
    onBroken,
    onFocus,
    onAction,
    onOpenPicture,
  }: Props = $props();

  const MAX_AVATARS = 3;

  const logo = $derived(imageUrl(game.images.logo));
  const logoUrl = $derived(logo && !isBroken(logo) ? logo : null);
  const ready = $derived(details.status === "ready" ? details : null);
  const store = $derived(ready?.store ?? null);
  const genres = $derived(genresLine(store));
  const credits = $derived(creditsLine(store));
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

  const installing = $derived(game.download && game.download.kind !== "update" ? game.download : null);
  const progress = $derived(installing ? installProgress(installing) : null);
  const isFocused = (row: DetailSpot["row"], index: number) => spot?.row === row && spot.index === index;

  const keyed = (index: number) => mode !== "keyboard" && isFocused("actions", index);

  const actionLabel = (action: DetailAction): string => {
    switch (action) {
      case "play":
        if (running) {
          return "Back to game";
        }
        if (!game.installed && game.store === "switch") {
          return "Convert";
        }
        if (!game.installed) {
          return "Install";
        }
        return "Play";
      case "settings":
        return "Settings";
      case "players":
        return "Players";
      case "achievements":
        return trophies ? `${trophies.unlocked} of ${trophies.total}` : "Achievements";
      case "else":
        return "Play something else";
      case "folder":
        return "Game folder";
      case "options":
        return "More";
    }
  };
</script>

<section class="detail" aria-label="{game.name} details">
  <div class="intro">
    <div class="chips">
      <span class="chip">{storeLabel(game.store)}</span>
      {#if running}
        <span class="chip live"><span class="live-dot"></span>Now playing</span>
      {:else if game.download}
        <span class="chip busy">{installing?.kind === "install" ? "Installing" : downloadLabel(game.download)}</span>
      {:else if !game.installed}
        <span class="chip">{game.store === "switch" ? "Not converted" : "Not installed"}</span>
      {:else}
        <span class="chip installed">Installed</span>
      {/if}
      {#if game.hidden}
        <span class="chip">Hidden from Home</span>
      {/if}
    </div>

    <div class="title-slot">
      {#if logoUrl}
        <img class="logo" class:light={game.images.logoIsDark} src={logoUrl} alt={game.name} onerror={() => onBroken(logoUrl)} />
      {:else}
        <h1>{game.name}</h1>
      {/if}
    </div>

    {#if genres}
      <p class="genres">{genres}</p>
    {/if}
    {#if store?.description}
      <p class="description">{store.description}</p>
    {:else if details.status === "loading" && game.store === "steam"}
      <p class="description muted">Loading the store page…</p>
    {/if}
    {#if credits}
      <p class="credits">{credits}</p>
    {/if}

    <div class="actions">
      {#each actions as action, index (action)}
        <button
          type="button"
          class="action"
          class:primary={action === "play" || action === "else"}
          class:focused={isFocused("actions", index)}
          class:complete={action === "achievements" && trophies !== null && trophies.unlocked === trophies.total}
          onpointerenter={() => onFocus({ row: "actions", index })}
          onclick={() => onAction(action)}
        >
          {#if action === "play"}
            {#if keyed(index)}
              <PadKey {mode} />
            {:else if !game.installed}
              <svg aria-hidden="true" width="0.18rem" height="0.18rem" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 18a4.5 4.5 0 0 1-.5-9A6 6 0 0 1 18 8a4 4 0 0 1 0 8" /><path d="M12 12v8M9 17l3 3 3-3" /></svg>
            {:else if running}
              <svg aria-hidden="true" width="0.18rem" height="0.18rem" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14M13 6l6 6-6 6" /></svg>
            {:else}
              <svg aria-hidden="true" width="0.18rem" height="0.18rem" viewBox="0 0 24 24"><path d="M6 3.8v16.4a1 1 0 0 0 1.5.9l13.2-8.2a1 1 0 0 0 0-1.8L7.5 2.9A1 1 0 0 0 6 3.8z" fill="currentColor" /></svg>
            {/if}
          {:else if action === "else"}
            {#if keyed(index)}<PadKey {mode} />{/if}
          {:else if action === "achievements"}
            <svg aria-hidden="true" width="0.18rem" height="0.18rem" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 21h8M12 17v4M7 4h10v5a5 5 0 0 1-10 0z" /><path d="M17 5h3v2a3 3 0 0 1-3 3M7 5H4v2a3 3 0 0 0 3 3" /></svg>
          {:else if action === "settings"}
            <svg aria-hidden="true" width="0.18rem" height="0.18rem" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h10M18 7h2M4 17h4M12 17h8" /><circle cx="16" cy="7" r="2" /><circle cx="10" cy="17" r="2" /></svg>
          {:else if action === "players"}
            <svg aria-hidden="true" width="0.18rem" height="0.18rem" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="9" cy="8" r="3" /><path d="M3 20a6 6 0 0 1 12 0" /><circle cx="17" cy="9" r="2.5" /><path d="M16 14.5a5 5 0 0 1 5 5.5" /></svg>
          {:else if action === "folder"}
            <svg aria-hidden="true" width="0.18rem" height="0.18rem" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /></svg>
          {:else}
            <svg aria-hidden="true" width="0.18rem" height="0.18rem" viewBox="0 0 24 24" fill="currentColor"><circle cx="5" cy="12" r="1.8" /><circle cx="12" cy="12" r="1.8" /><circle cx="19" cy="12" r="1.8" /></svg>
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
        <span class="stat-label">{progress.note}</span>
      </div>
      <div
        class="install-track"
        role="progressbar"
        aria-label="Installing {game.name}"
        aria-valuemin="0"
        aria-valuemax="100"
        aria-valuenow={installing.percent ?? undefined}
      >
        <span style:width="{installing.percent ?? 0}%"></span>
      </div>
    </section>
  {:else}
  <div class="stats" aria-label="About this game">
    <div class="stat">
      <span class="stat-label">Play time</span>
      <span class="stat-value">{playTime ?? (game.playTime === 0 ? "Not played yet" : "—")}</span>
      {#if recent > 0}
        <span class="stat-note">{durationLabel(recent)} in the last 2 weeks</span>
      {/if}
      {#if played.length > 0}
        <span class="spark" role="img" aria-label="Your play time on {game.name} per week, over the last 12 weeks">
          {#each weeks as week, index (index)}
            <span
              class="spark-bar"
              class:current={week.current}
              style:height="{week.minutes === 0 ? 0.02 : Math.max(0.04, (week.minutes / busiestWeek) * 0.26)}rem"
            ></span>
          {/each}
        </span>
      {/if}
    </div>
    <div class="stat">
      <span class="stat-label">Last played</span>
      <span class="stat-value">{running ? "Right now" : (lastPlayed ?? (game.playTime === null ? "—" : "Never"))}</span>
      {#if lastSession && !running}
        <span class="stat-note">Last session {durationLabel(sessionMinutes(lastSession))}</span>
      {/if}
      {#if played.length > 1}
        <span class="stat-note">Longest {durationLabel(longest)}</span>
      {/if}
    </div>
    <div class="stat">
      <span class="stat-label">Friends playing</span>
      <span class="stat-row">
        <span class="stat-value">{friends.length > 0 ? friends.length : "None"}</span>
        {#if friends.length > 0}
          <span class="avatars" aria-label={friends.map((friend) => friend.name).join(", ")}>
            {#each friends.slice(0, MAX_AVATARS) as friend (friend.id)}
              <span class="avatar" style:background={placeholderArt(friend.name)}>
                {#if friend.avatar}
                  <img src={friend.avatar} alt="" />
                {:else}
                  {friend.name.slice(0, 1).toUpperCase()}
                {/if}
              </span>
            {/each}
          </span>
        {/if}
      </span>
    </div>
    <div class="stat">
      <span class="stat-label">Storage</span>
      <span class="stat-value">{game.installed ? (size ?? "—") : "Not installed"}</span>
      {#if folder && game.installed}
        <span class="stat-note" title={ready?.installDir ?? undefined}>{folder}</span>
      {/if}
    </div>
  </div>

  {/if}

  {#if gallery && !installing}
    <section class="pictures" aria-label={gallery.title}>
      <h2>{gallery.title}</h2>
      <div class="strip">
        {#each gallery.pictures as picture, index (picture.full)}
          {@const thumb = imageUrl(picture.thumbnail)}
          <button
            type="button"
            class="picture"
            class:focused={isFocused("pictures", index)}
            aria-label="Open screenshot {index + 1} of {gallery.pictures.length}"
            bind:this={pictureButtons[index]}
            onpointerenter={() => onFocus({ row: "pictures", index })}
            onclick={() => onOpenPicture(index)}
          >
            {#if thumb && !isBroken(thumb)}
              <img src={thumb} alt="" loading="lazy" decoding="async" onerror={() => onBroken(thumb)} />
            {/if}
          </button>
        {/each}
      </div>
    </section>
  {/if}
</section>

<style>
  .detail {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 0.22rem;
    padding-bottom: 0.08rem;
    animation: rise 0.3s var(--ease);
  }

  .intro {
    flex: 1;
    min-height: 0;
    max-width: 6.8rem;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    gap: 0.12rem;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.08rem;
  }

  .chip {
    padding: 0.05rem 0.12rem;
    border-radius: 9.99rem;
    background: var(--glass);
    border: 0.01rem solid rgba(255, 255, 255, 0.12);
    font-size: 0.13rem;
    font-weight: 600;
    display: flex;
    align-items: center;
    gap: 0.07rem;
  }

  .chip.installed {
    background: rgba(48, 209, 88, 0.16);
    border-color: rgba(48, 209, 88, 0.35);
    color: #7ee2a0;
  }

  .chip.live {
    color: var(--live-text);
  }

  .chip.busy {
    color: #64d2ff;
  }

  .live-dot {
    width: 0.07rem;
    height: 0.07rem;
    border-radius: 9.99rem;
    background: var(--live);
  }

  .title-slot {
    flex: 0 1 1.1rem;
    min-height: 0.6rem;
    display: flex;
    align-items: flex-end;
  }

  .logo {
    max-width: 5.2rem;
    max-height: 100%;
    object-fit: contain;
    object-position: left bottom;
    filter: drop-shadow(0 0.06rem 0.3rem rgba(0, 0, 0, 0.45));
  }

  .logo.light {
    filter: brightness(0) invert(1) drop-shadow(0 0.06rem 0.3rem rgba(0, 0, 0, 0.45));
  }

  h1 {
    margin: 0;
    font-size: 0.6rem;
    line-height: 1.02;
    font-weight: 800;
    letter-spacing: -0.03em;
    text-shadow: 0 0.06rem 0.4rem rgba(0, 0, 0, 0.35);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .genres {
    margin: 0;
    font-size: 0.17rem;
    font-weight: 600;
    color: #e5e5ea;
  }

  .description {
    margin: 0;
    max-width: 6rem;
    font-size: 0.16rem;
    line-height: 1.5;
    color: #d1d1d6;
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .description.muted,
  .credits {
    color: var(--text-tertiary);
  }

  .credits {
    margin: 0;
    font-size: 0.14rem;
  }

  .actions {
    margin-top: 0.08rem;
    display: flex;
    flex-wrap: wrap;
    gap: 0.12rem;
  }

  .action {
    height: 0.52rem;
    padding: 0 0.22rem;
    border-radius: 9.99rem;
    border: 0.01rem solid rgba(255, 255, 255, 0.16);
    background: rgba(255, 255, 255, 0.12);
    color: var(--text);
    font-size: 0.15rem;
    font-weight: 600;
    display: flex;
    align-items: center;
    gap: 0.1rem;
    cursor: pointer;
    transition:
      background 0.15s ease,
      color 0.15s ease,
      box-shadow 0.15s ease,
      transform 0.15s ease;
  }

  .action.primary {
    height: 0.58rem;
    padding: 0 0.28rem;
    line-height: 1;
    border: 0;
    background: rgba(245, 245, 247, 0.92);
    color: var(--bg);
    font-size: 0.18rem;
  }

  .action.complete svg {
    color: #ffd60a;
  }

  .action.focused {
    transform: scale(1.04);
    box-shadow:
      0 0 0 0.03rem var(--bg),
      0 0 0 0.055rem var(--text);
  }

  .action.primary.focused {
    background: #fff;
  }

  .action:focus-visible {
    outline: none;
  }

  .error {
    margin: 0;
    font-size: 0.15rem;
    color: #ff8a80;
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 0.16rem;
  }

  .stat {
    min-width: 0;
    padding: 0.16rem 0.2rem;
    border-radius: 0.18rem;
    background: rgba(255, 255, 255, 0.07);
    border: 0.01rem solid rgba(255, 255, 255, 0.1);
    display: flex;
    flex-direction: column;
    gap: 0.06rem;
  }

  .install {
    margin: 0.14rem 0 0.28rem;
    display: flex;
    flex-direction: column;
    gap: 0.14rem;
  }

  .install-title {
    font-size: 0.28rem;
    font-weight: 600;
    letter-spacing: -0.01em;
    font-variant-numeric: tabular-nums;
  }

  .install-line {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }

  .install-track {
    height: 0.08rem;
    border-radius: 0.04rem;
    background: rgba(255, 255, 255, 0.16);
  }

  .install-track span {
    display: block;
    height: 100%;
    border-radius: 0.04rem;
    background: var(--text);
  }

  .stat-label {
    font-size: 0.13rem;
    font-weight: 500;
    color: var(--text-tertiary);
  }

  .stat-value {
    font-size: 0.26rem;
    font-weight: 700;
    letter-spacing: -0.02em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .stat-row {
    display: flex;
    align-items: center;
    gap: 0.12rem;
  }

  .stat-note {
    font-size: 0.13rem;
    color: var(--text-tertiary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .spark {
    margin-top: 0.04rem;
    height: 0.26rem;
    display: flex;
    align-items: flex-end;
    gap: 0.03rem;
  }

  .spark-bar {
    flex: 1;
    border-radius: 0.02rem;
    background: rgba(255, 255, 255, 0.24);
  }

  .spark-bar.current {
    background: var(--text);
  }

  .avatars {
    display: flex;
  }

  .avatar {
    width: 0.28rem;
    height: 0.28rem;
    border-radius: 9.99rem;
    border: 0.02rem solid #1f1f23;
    overflow: hidden;
    display: grid;
    place-items: center;
    font-size: 0.12rem;
    font-weight: 700;
  }

  .avatar + .avatar {
    margin-left: -0.08rem;
  }

  .avatar img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .pictures {
    display: flex;
    flex-direction: column;
    gap: 0.12rem;
  }

  h2 {
    margin: 0;
    font-size: 0.17rem;
    font-weight: 600;
  }

  .strip {
    display: flex;
    gap: 0.16rem;
    overflow-x: auto;
    /* Room for the focused screenshot: it grows 4% and gets a 0.055rem ring,
       which the sideways scrolling would otherwise clip. */
    margin: -0.16rem calc(var(--gutter) * -1) 0;
    padding: 0.16rem var(--gutter);
    scroll-padding: 0 var(--gutter);
    scrollbar-width: none;
  }

  .strip::-webkit-scrollbar {
    display: none;
  }

  .picture {
    flex: 0 0 calc((100% - 0.8rem) / 5.4);
    aspect-ratio: 16 / 9;
    padding: 0;
    border: 0;
    border-radius: 0.14rem;
    overflow: hidden;
    background: rgba(255, 255, 255, 0.08);
    cursor: pointer;
    transition:
      transform 0.15s ease,
      box-shadow 0.15s ease;
  }

  .picture img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .picture.focused {
    transform: scale(1.04);
    box-shadow:
      0 0 0 0.03rem var(--bg),
      0 0 0 0.055rem var(--text);
  }

  .picture:focus-visible {
    outline: none;
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(0.24rem);
    }
  }
</style>
