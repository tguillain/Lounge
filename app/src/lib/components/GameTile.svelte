<script lang="ts">
  import { imageUrl } from "$lib/api";
  import DownloadProgress from "./DownloadProgress.svelte";
  import { placeholderArt } from "$lib/format";
  import type { Game } from "$lib/types";

  type Props = {
    game: Game;
    selected: boolean;
    /** The controller is on this card: ringed, lifted and casting its light. */
    focused: boolean;
    running: boolean;
    isBroken: (url: string) => boolean;
    onBroken: (url: string) => void;
    onSelect: () => void;
    onLaunch: () => void;
    onOptions: () => void;
  };

  let { game, selected, focused, running, isBroken, onBroken, onSelect, onLaunch, onOptions }: Props = $props();

  const header = $derived(imageUrl(game.images.header));
  const url = $derived(header !== null && !isBroken(header) ? header : null);

  const handleClick = () => (selected ? onLaunch() : onSelect());

  const handleContextMenu = (event: MouseEvent) => {
    event.preventDefault();
    onOptions();
  };
</script>

<button
  type="button"
  class="tile"
  class:focused
  class:hidden-game={game.hidden}
  aria-label={game.hidden ? `${game.name} (hidden)` : game.name}
  aria-pressed={selected}
  onclick={handleClick}
  oncontextmenu={handleContextMenu}
>
  {#if focused}
    <span class="lit" aria-hidden="true" style:background={url ? `center / cover url("${url}")` : placeholderArt(game.name)}></span>
  {/if}
  <span class="art" style:background={url ? undefined : placeholderArt(game.name)}>
    <span class="pic">
      {#if url}
        <img src={url} alt="" draggable="false" decoding="async" onerror={() => onBroken(url)} />
      {:else}
        <span class="name">{game.name}</span>
      {/if}
    </span>
    {#if running}
      <DownloadProgress label="Now playing" />
    {:else if game.download}
      <DownloadProgress download={game.download} />
    {/if}
  </span>
</button>

<style>
  .tile {
    position: relative;
    flex: 0 0 auto;
    width: 4.1rem;
    height: 2.31rem;
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }

  .tile:focus-visible {
    outline: none;
  }

  .lit,
  .art,
  .pic {
    position: absolute;
    inset: 0;
  }

  .lit {
    filter: blur(0.44rem) saturate(1.6) brightness(1.5);
    transform: scale(1.22);
    animation: light 0.28s ease;
  }

  /* The light stays behind every cover, the neighbours' included. */
  .lit {
    z-index: 0;
  }

  .art {
    z-index: 1;
    border-radius: var(--radius-tile);
    overflow: hidden;
    transition:
      transform 0.28s var(--ease),
      box-shadow 0.28s ease;
  }

  .pic {
    filter: brightness(0.62);
    transition: filter 0.28s ease;
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .focused .art {
    z-index: 2;
    transform: scale(1.1);
    box-shadow:
      var(--ring),
      var(--lift);
  }

  .focused .pic {
    filter: none;
  }

  .hidden-game .art {
    opacity: 0.55;
  }

  .name {
    position: absolute;
    left: 0.24rem;
    right: 0.24rem;
    bottom: 0.2rem;
    font-size: 0.29rem;
    font-weight: 700;
    text-align: left;
    text-shadow: 0 0.02rem 0.12rem rgba(0, 0, 0, 0.5);
  }

  @keyframes light {
    from {
      opacity: 0;
    }
  }
</style>
