<script lang="ts">
  import type { Snippet } from "svelte";
  import { imageUrl } from "$lib/api";
  import { placeholderArt } from "$lib/format";
  import type { Game } from "$lib/types";

  type Props = { game: Game | null; fallbackName: string; playing?: boolean; lines: string[]; children?: Snippet };

  let { game, fallbackName, playing = false, lines, children }: Props = $props();

  let broken = $state<string | null>(null);
  const url = $derived(imageUrl(game?.images.header ?? game?.images.hero ?? null));
</script>

<section class="block" aria-label={playing ? "Now playing" : "Game"}>
  <div class="game">
    <span class="art" style:background={placeholderArt(game?.name ?? fallbackName)}>
      {#if url && url !== broken}
        <img src={url} alt="" onerror={() => (broken = url)} />
      {/if}
    </span>
    <span class="details">
      {#if playing}
        <span class="playing"><span class="live"></span>Now playing</span>
      {/if}
      <span class="name ellipsis">{game?.name ?? fallbackName}</span>
      {#each lines as line (line)}
        <small class="ellipsis">{line}</small>
      {/each}
    </span>
  </div>
  {@render children?.()}
</section>

<style>
  .game {
    display: flex;
    align-items: center;
    gap: 0.16rem;
  }

  .art {
    flex: none;
    width: 1.42rem;
    height: 0.8rem;
    border-radius: 0.16rem;
    overflow: hidden;
  }

  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .details {
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .playing {
    display: flex;
    align-items: center;
    gap: 0.06rem;
    font-size: 0.13rem;
    font-weight: 600;
    color: var(--live-text);
  }

  .live {
    width: 0.07rem;
    height: 0.07rem;
    border-radius: 50%;
    background: var(--live);
  }

  .name {
    margin: 0.02rem 0 0.01rem;
    font-size: 0.18rem;
    font-weight: 700;
  }
</style>
