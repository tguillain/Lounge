<script lang="ts">
  import { imageUrl } from "$lib/api";
  import { placeholderArt, sizeLabel } from "$lib/format";
  import type { Game, SteamLibrary } from "$lib/types";

  type Props = {
    game: Game;
    libraries: SteamLibrary[] | null;
    focusedIndex: number;
    isBroken: (url: string) => boolean;
    onBroken: (url: string) => void;
    onFocus: (index: number) => void;
    onContinue: () => void;
    onCancel: () => void;
  };

  let { game, libraries, focusedIndex, isBroken, onBroken, onFocus, onContinue, onCancel }: Props = $props();

  const buttons: HTMLButtonElement[] = [];

  $effect(() => {
    buttons[focusedIndex]?.scrollIntoView({ block: "nearest" });
  });

  const header = $derived(imageUrl(game.images.header));
  const art = $derived(header && !isBroken(header) ? header : null);
  const usedShare = (library: SteamLibrary): number =>
    library.totalBytes > 0 ? Math.round(((library.totalBytes - library.freeBytes) / library.totalBytes) * 100) : 0;
</script>

<div class="backdrop" role="presentation" onclick={onCancel}></div>
<div class="dialog surface" role="dialog" aria-modal="true" aria-labelledby="install-title" tabindex="-1">
  <div class="heading">
    <span class="art" style:background={art ? undefined : placeholderArt(game.name)}>
      {#if art}
        <img src={art} alt="" onerror={() => onBroken(art)} />
      {/if}
    </span>
    <div>
      <span class="eyebrow">Install</span>
      <h2 id="install-title">{game.name}</h2>
    </div>
  </div>

  <div class="libraries">
    <span class="label">Your Steam libraries</span>
    {#if libraries === null}
      <span class="library loading" aria-busy="true"></span>
    {:else if libraries.length === 0}
      <p class="note">Lounge couldn't read your Steam libraries. Steam still lets you pick one.</p>
    {:else}
      <div class="drives">
        {#each libraries as library (library.path)}
          <div class="library">
            <div class="library-line">
              <span class="path">{library.path}</span>
              <span class="free">
                {#if library.totalBytes > 0}
                  {sizeLabel(library.freeBytes) ?? "0 GB"} free of {sizeLabel(library.totalBytes)}
                {/if}
              </span>
            </div>
            <span class="track"><span class="fill" style:width="{usedShare(library)}%"></span></span>
          </div>
        {/each}
      </div>
    {/if}
    <p class="note">Steam asks which drive to use and shows the game's size. Lounge comes back on its own once the download starts.</p>
  </div>

  <div class="buttons">
    <button type="button" class="btn" class:focused={focusedIndex === 0} bind:this={buttons[0]} onpointerenter={() => onFocus(0)} onclick={onContinue}>
      <svg aria-hidden="true" width="0.1841rem" height="0.1841rem" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 18a4.5 4.5 0 0 1-.5-9A6 6 0 0 1 18 8a4 4 0 0 1 0 8" /><path d="M12 12v8M9 17l3 3 3-3" /></svg>
      Continue in Steam
    </button>
    <button type="button" class="btn" class:focused={focusedIndex === 1} bind:this={buttons[1]} onpointerenter={() => onFocus(1)} onclick={onCancel}>Cancel</button>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 30;
    background: rgba(5, 5, 7, 0.62);
  }

  .dialog {
    position: fixed;
    z-index: 31;
    left: 50%;
    top: 50%;
    width: min(6.3426rem, calc(100vw - 0.3286rem));
    /* Centred, it stops above the button hints at the bottom of the screen. */
    max-height: calc(100vh - 1.488rem);
    overflow-y: auto;
    padding: 0.3038rem;
    box-sizing: border-box;
    transform: translate(-50%, -50%);
    display: flex;
    flex-direction: column;
    gap: 0.2046rem;
  }

  .heading {
    display: flex;
    align-items: center;
    gap: 0.1612rem;
  }

  .art {
    flex: 0 0 auto;
    width: 1.147rem;
    height: 0.5332rem;
    border-radius: 0.1054rem;
    overflow: hidden;
  }

  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .eyebrow {
    font-size: 0.1426rem;
    font-weight: 600;
    color: var(--text-tertiary);
  }

  h2 {
    margin: 0.0186rem 0 0;
    font-size: 0.2666rem;
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .heading,
  .label,
  .note,
  .buttons {
    flex: none;
  }

  .libraries,
  .drives {
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 0.1054rem;
  }

  /* With many drives only their list scrolls: the buttons keep their margin. */
  .drives {
    overflow-y: auto;
  }

  .label {
    font-size: 0.1426rem;
    font-weight: 600;
    color: var(--text-secondary);
  }

  .library {
    flex: none;
    padding: 0.1426rem 0.1612rem;
    border-radius: 0.1612rem;
    background: var(--fill-soft);
    display: flex;
    flex-direction: column;
    gap: 0.0806rem;
  }

  .library.loading {
    height: 0.5332rem;
    animation: pulse 1.4s ease-in-out infinite;
  }

  .library-line {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 0.124rem;
  }

  .path {
    min-width: 0;
    font-size: 0.155rem;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .free {
    flex-shrink: 0;
    font-size: 0.1426rem;
    color: var(--text-secondary);
    font-variant-numeric: tabular-nums;
  }

  .track {
    height: 0.062rem;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.1);
    overflow: hidden;
  }

  .fill {
    display: block;
    height: 100%;
    background: rgba(255, 255, 255, 0.45);
  }

  .note {
    margin: 0;
    font-size: 0.1426rem;
    line-height: 1.45;
    color: var(--text-tertiary);
  }

  .buttons {
    display: flex;
    gap: 0.1054rem;
  }

  .buttons .btn {
    height: 0.4464rem;
    font-size: 0.1612rem;
  }

  .buttons .btn:focus-visible {
    outline: none;
  }

  @keyframes pulse {
    50% {
      opacity: 0.5;
    }
  }
</style>
