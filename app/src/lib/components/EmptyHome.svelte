<script lang="ts" module>
  export type EmptyAction = { label: string; run: () => void };
  export type StoreLine = { name: string; status: string };
</script>

<script lang="ts">
  import type { InputMode } from "$lib/input/gamepad-mapping";
  import PadKey from "./PadKey.svelte";
  type Props = {
    title: string;
    body: string;
    actions: EmptyAction[];
    mode: InputMode;
    focusedIndex: number;
    /** What Lounge found for each store, and the heading over it. */
    heading: string;
    stores: StoreLine[];
    onFocus: (index: number) => void;
  };

  let { title, body, actions, focusedIndex, mode, heading, stores, onFocus }: Props = $props();
</script>

<section class="empty" aria-label={title}>
  <h1>{title}</h1>
  <p>{body}</p>
  {#if actions.length > 0}
    <div class="actions">
      {#each actions as action, index (action.label)}
        <button
          type="button"
          class="btn"
          class:focused={index === focusedIndex}
          onpointerenter={() => onFocus(index)}
          onclick={action.run}>{#if mode !== "keyboard" && index === focusedIndex}<PadKey {mode} />{/if}{action.label}</button
        >
      {/each}
    </div>
  {/if}
</section>

{#if stores.length > 0}
  <section class="stores" aria-label="Stores">
    <h2>{heading}</h2>
    <ul>
      {#each stores as store (store.name)}
        <li>
          <span class="name">{store.name}</span>
          <span class="status">{store.status}</span>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<div class="shelf" aria-hidden="true">
  {#each [0, 1, 2, 3, 4] as slot (slot)}
    <div></div>
  {/each}
</div>

<style>
  .empty {
    position: absolute;
    left: var(--gutter);
    bottom: 4.3rem;
    width: 7.192rem;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
  }

  h1 {
    margin: 0;
    font-size: 0.471rem;
    line-height: 0.57rem;
    font-weight: 700;
    letter-spacing: -0.025em;
  }

  p {
    max-width: 5.952rem;
    margin: 0.099rem 0 0;
    font-size: 0.192rem;
    line-height: 0.26rem;
    color: rgba(255, 255, 255, 0.84);
    text-wrap: pretty;
  }

  .actions {
    margin-top: 0.223rem;
    display: flex;
    gap: 0.149rem;
  }

  .actions .btn:first-child {
    padding: 0 0.273rem;
  }

  .stores {
    position: absolute;
    right: var(--gutter);
    bottom: 4.3rem;
    width: 2.356rem;
    display: flex;
    flex-direction: column;
    gap: 0.124rem;
  }

  h2 {
    margin: 0;
    font-size: 0.155rem;
    line-height: 0.198rem;
    font-weight: 600;
    color: rgba(255, 255, 255, 0.78);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 0.124rem;
  }

  li {
    display: flex;
    flex-direction: column;
  }

  .name {
    line-height: 0.223rem;
    font-weight: 600;
  }

  .status {
    font-size: 0.155rem;
    line-height: 0.198rem;
    font-weight: 500;
    color: rgba(255, 255, 255, 0.78);
  }

  .shelf {
    position: absolute;
    left: var(--gutter);
    bottom: 1.02rem;
    display: flex;
    gap: 0.4rem;
  }

  .shelf div {
    flex: 0 0 4.1rem;
    height: 2.31rem;
    border-radius: var(--radius-tile);
    background: linear-gradient(180deg, #1b1b1f, #141417);
  }
</style>
