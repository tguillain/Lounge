<script lang="ts">
  import { imageUrl } from "$lib/api";
  import { downloadLabel } from "$lib/downloads";
  import { placeholderArt } from "$lib/format";
  import DownloadProgress from "./DownloadProgress.svelte";
  import Icon from "./Icon.svelte";
  import { SORT_LABELS, sortDetail, type LibraryFilter, type LibrarySort, type SidebarItem } from "$lib/library";
  import type { InputMode } from "$lib/input/gamepad-mapping";
  import type { Game } from "$lib/types";

  type Props = {
    games: Game[];
    sidebar: SidebarItem[];
    activeFilter: LibraryFilter;
    sort: LibrarySort;
    focusedIndex: number | null;
    focusedControl: number | null;
    runningGameId: string | null;
    search: string;
    now: Date;
    mode: InputMode;
    isBroken: (url: string) => boolean;
    onBroken: (url: string) => void;
    onControl: (item: SidebarItem) => void;
    onClearSearch: () => void;
    onFocusGame: (index: number) => void;
    onActivate: (game: Game) => void;
    onOptions: (game: Game) => void;
    onColumns: (columns: number) => void;
  };

  let {
    games,
    sidebar,
    activeFilter,
    sort,
    focusedIndex,
    focusedControl,
    runningGameId,
    search,
    now,
    mode,
    isBroken,
    onBroken,
    onControl,
    onClearSearch,
    onFocusGame,
    onActivate,
    onOptions,
    onColumns,
  }: Props = $props();

  const SEARCH_GLYPHS: Record<InputMode, string> = { playstation: "□", xbox: "X", keyboard: "/" };

  let grid = $state<HTMLDivElement>();
  let gridWidth = $state(0);
  const cards: HTMLButtonElement[] = [];
  const controls: HTMLButtonElement[] = [];

  /** The top fade only once something has scrolled under the bar: at rest it
   *  would take the light above the first row. */
  let scrolled = $state(false);

  const revealFocused = () => {
    if (focusedIndex !== null) {
      requestAnimationFrame(() => focusedIndex !== null && cards[focusedIndex]?.scrollIntoView({ block: "nearest" }));
    }
  };

  const coverUrl = (game: Game): string | null => {
    const url = imageUrl(game.images.cover);
    return url && !isBroken(url) ? url : null;
  };

  const detail = (game: Game): string => {
    if (game.id === runningGameId) {
      return "Now playing";
    }
    return game.download ? downloadLabel(game.download) : sortDetail(game, sort, now.getTime() / 1000);
  };

  const handleClick = (game: Game, index: number) => (index === focusedIndex ? onActivate(game) : onFocusGame(index));

  const handleContextMenu = (event: MouseEvent, game: Game, index: number) => {
    event.preventDefault();
    onFocusGame(index);
    onOptions(game);
  };

  const emptyMessage = $derived(
    search
      ? `No games match “${search}”.`
      : activeFilter === "hidden"
        ? "You haven't hidden any games."
        : activeFilter === "not-installed"
          ? "Every Steam game you own is installed."
          : "No games here.",
  );

  $effect(() => {
    if (!grid || gridWidth === 0) {
      return;
    }
    onColumns(Math.max(1, getComputedStyle(grid).gridTemplateColumns.split(" ").length));
  });

  $effect(() => {
    if (focusedIndex !== null) {
      cards[focusedIndex]?.scrollIntoView({ block: "nearest", behavior: "smooth" });
    }
  });

  $effect(() => {
    if (focusedControl !== null) {
      controls[focusedControl]?.scrollIntoView({ block: "nearest" });
    }
  });
</script>

<svelte:window onresize={revealFocused} />

<section class="library" class:scrolled aria-label="Library">
  {#if games.length === 0}
    <p class="empty">{emptyMessage}</p>
  {:else}
    <div class="scroller" onscroll={(event) => (scrolled = event.currentTarget.scrollTop > 2)}>
      <div class="grid" bind:this={grid} bind:clientWidth={gridWidth}>
        {#each games as game, index (game.id)}
          {@const cover = coverUrl(game)}
          {@const focused = index === focusedIndex}
          <button
            type="button"
            class="card"
            class:focused
            class:hidden-game={game.hidden}
            bind:this={cards[index]}
            aria-label="{game.name}, {detail(game)}"
            onclick={() => handleClick(game, index)}
            oncontextmenu={(event) => handleContextMenu(event, game, index)}
          >
            {#if focused}
              <span class="lit" aria-hidden="true" style:background={cover ? `center / cover url("${cover}")` : placeholderArt(game.name)}></span>
            {/if}
            <span class="art" style:background={cover ? undefined : placeholderArt(game.name)}>
              <span class="pic">
                {#if cover}
                  <img src={cover} alt="" draggable="false" loading="lazy" decoding="async" onerror={() => onBroken(cover)} />
                {:else}
                  <span class="cover-name">{game.name}</span>
                {/if}
              </span>
              {#if game.download && game.id !== runningGameId}
                <DownloadProgress download={game.download} />
              {/if}
            </span>
            <span class="caption">
              <span class="name">{game.name}</span>
              <span class="detail">{detail(game)}</span>
            </span>
          </button>
        {/each}
      </div>
    </div>
  {/if}

  <aside aria-label="Library filters">
    {#each sidebar as item, index (item.kind === "filter" ? item.filter.id : item.kind === "sort" ? item.sort : "search")}
      {#if item.kind === "sort" && sidebar[index - 1]?.kind !== "sort"}
        <h2>Sort by</h2>
      {/if}
      <button
        type="button"
        class="row"
        class:search={item.kind === "search"}
        class:on={item.kind === "filter" && item.filter.id === activeFilter}
        class:focused={index === focusedControl}
        aria-pressed={item.kind === "filter" ? item.filter.id === activeFilter : item.kind === "sort" ? item.sort === sort : undefined}
        bind:this={controls[index]}
        onclick={() => (item.kind === "search" && search ? onClearSearch() : onControl(item))}
      >
        {#if item.kind === "search"}
          <span class="text">
            <Icon name="search" size={19} />
            <span class="query">{search ? `“${search}”` : "Search"}</span>
          </span>
          {#if search}
            <span class="glyph"><Icon name="close" size={14} /></span>
          {:else}
            <span class="glyph" aria-hidden="true">
              {#if mode === "playstation"}
                <svg viewBox="0 0 24 24"><path d="M6.4 6.4h11.2v11.2H6.4z" /></svg>
              {:else}
                {SEARCH_GLYPHS[mode]}
              {/if}
            </span>
          {/if}
        {:else if item.kind === "filter"}
          <span class="text">{item.filter.label}</span>
          <span class="count">{item.filter.count}</span>
        {:else}
          <span class="text">{SORT_LABELS[item.sort]}</span>
          {#if item.sort === sort}
            <span class="check"><Icon name="check" size={18} /></span>
          {/if}
        {/if}
      </button>
    {/each}
  </aside>
</section>

<style>
  .library {
    position: absolute;
    inset: 0;
  }

  /* Covers scroll under the top bar and the hints, and fade there. */
  .scroller {
    position: absolute;
    left: 0;
    right: 0;
    top: 0;
    bottom: 0;
    overflow-y: auto;
    /* The left edge is the screen's: the light of the first column passes behind the filters. */
    padding: 1.36rem 0.6rem 1.7rem 3.96rem;
    scrollbar-width: none;
  }

  .scroller::-webkit-scrollbar {
    display: none;
  }

  .library::before,
  .library::after {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    z-index: 3;
    pointer-events: none;
  }

  .library::before {
    top: 0;
    height: 1.64rem;
    background: linear-gradient(180deg, var(--bg) 0, var(--bg) 1.14rem, rgba(11, 11, 13, 0));
    opacity: 0;
    transition: opacity 0.2s ease;
  }

  .library.scrolled::before {
    opacity: 1;
  }

  .library::after {
    bottom: 0;
    height: 1.7rem;
    background: linear-gradient(0deg, var(--bg) 0, var(--bg) 0.7rem, rgba(10, 10, 12, 0.8) 1rem, rgba(10, 10, 12, 0) 1.7rem);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, 2.56rem);
    column-gap: 0.44rem;
    row-gap: 0.44rem;
  }

  .card {
    position: relative;
    width: 2.56rem;
    height: 4.46rem;
    padding: 0;
    border: 0;
    background: none;
    text-align: left;
    color: rgba(255, 255, 255, 0.86);
    cursor: pointer;
    scroll-margin: 1.68rem 0 2.2rem;
  }

  .card:focus-visible {
    outline: none;
  }

  .card.focused {
    color: var(--text);
  }

  .lit,
  .art {
    position: absolute;
    left: 0;
    top: 0;
    width: 2.56rem;
    height: 3.84rem;
  }

  /* The light stays behind every cover, the neighbours' included. */
  .lit {
    z-index: 0;
    filter: blur(0.52rem) saturate(1.6) brightness(1.35);
    transform: scale(1.24);
    animation: light 0.28s ease;
  }

  .art {
    z-index: 1;
    border-radius: 0.18rem;
    overflow: hidden;
    transition:
      transform 0.28s var(--ease),
      box-shadow 0.28s ease;
  }

  .pic {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: flex-end;
    filter: brightness(0.74);
    transition: filter 0.28s ease;
  }

  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .focused .art {
    z-index: 4;
    transform: scale(1.1);
    box-shadow:
      var(--ring),
      var(--lift);
  }

  .focused .pic {
    filter: none;
  }

  .hidden-game .art {
    opacity: 0.6;
  }

  .cover-name {
    position: relative;
    padding: 0.2rem;
    font-size: 0.29rem;
    font-weight: 700;
  }

  .caption {
    position: absolute;
    left: 0;
    top: 4rem;
    width: 2.56rem;
    display: flex;
    flex-direction: column;
    transition: transform 0.28s var(--ease);
  }

  .focused .caption {
    z-index: 4;
    transform: translateY(0.2rem);
  }

  .name {
    font-size: 0.165rem;
    line-height: 0.22rem;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .detail {
    font-size: 0.145rem;
    line-height: 0.2rem;
    font-weight: 500;
    opacity: 0.84;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* Rayons concentriques : panneau 28, marge 10, lignes 18. */
  aside {
    position: absolute;
    z-index: 4;
    left: var(--gutter);
    top: 1.36rem;
    width: 2.88rem;
    padding: 0.1rem;
    border-radius: 0.28rem;
    display: flex;
    flex-direction: column;
    background: linear-gradient(160deg, rgba(255, 255, 255, 0.16), rgba(255, 255, 255, 0.05) 45%, rgba(255, 255, 255, 0.09));
    backdrop-filter: blur(0.28rem) saturate(1.9) brightness(1.12);
    box-shadow:
      inset 0 0.012rem 0.006rem rgba(255, 255, 255, 0.5),
      inset 0.01rem 0 0.01rem rgba(255, 255, 255, 0.18),
      inset 0 -0.01rem 0.006rem rgba(255, 255, 255, 0.2),
      inset 0 0 0.24rem rgba(255, 255, 255, 0.07),
      0 0.18rem 0.5rem rgba(0, 0, 0, 0.35);
  }


  aside::-webkit-scrollbar {
    display: none;
  }

  .row {
    flex: none;
    height: 0.44rem;
    padding: 0 0.15rem;
    border: 0;
    border-radius: 0.18rem;
    background: transparent;
    color: var(--text-secondary);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.099rem;
    font-size: 0.165rem;
    font-weight: 500;
    text-align: left;
    cursor: pointer;
  }

  .search {
    margin-bottom: 0.174rem;
  }

  .row.on {
    background: rgba(255, 255, 255, 0.16);
    color: var(--text);
    font-weight: 600;
  }

  .row.focused {
    background: #fff;
    color: var(--bg);
  }

  .row:focus-visible {
    outline: none;
  }

  .text {
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 0.099rem;
  }

  .query {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .count {
    font-size: 0.155rem;
    font-weight: 500;
    opacity: 0.84;
    font-variant-numeric: tabular-nums;
  }

  .check {
    margin-right: -0.037rem;
  }

  .glyph {
    flex: none;
    width: 0.248rem;
    height: 0.248rem;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.2);
    color: var(--text);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 0.143rem;
    font-weight: 600;
  }

  .glyph svg {
    width: 0.149rem;
    height: 0.149rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.6;
    stroke-linejoin: round;
  }

  .focused .glyph {
    background: rgba(11, 11, 13, 0.12);
    color: var(--bg);
  }

  h2 {
    margin: 0.198rem 0 0.062rem;
    padding: 0 0.15rem;
    font-size: 0.143rem;
    line-height: 0.186rem;
    font-weight: 600;
    color: rgba(255, 255, 255, 0.62);
  }

  .empty {
    position: absolute;
    left: 4.8rem;
    top: 1.68rem;
    margin: 0;
    font-size: 0.31rem;
    color: var(--text-secondary);
  }

  /* Forced colors drop the gradients: solid bands keep the covers off the bar and the hints. */
  @media (forced-colors: active) {
    .library::before,
    .library::after {
      forced-color-adjust: none;
      height: 1.14rem;
      background: Canvas;
    }
  }

  @keyframes light {
    from {
      opacity: 0;
    }
  }
</style>
