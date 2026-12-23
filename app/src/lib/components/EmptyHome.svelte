<script lang="ts" module>
  export type EmptyAction = { label: string; run: () => void };
  export type StoreLine = { name: string; status: string };
</script>

<script lang="ts">
  type Props = {
    title: string;
    body: string;
    actions: EmptyAction[];
    focusedIndex: number;
    /** What Lounge found for each store, and the heading over it. */
    heading: string;
    stores: StoreLine[];
    onFocus: (index: number) => void;
  };

  let { title, body, actions, focusedIndex, heading, stores, onFocus }: Props = $props();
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
          onclick={action.run}>{action.label}</button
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
    bottom: 4.88rem;
    width: 11.6rem;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
  }

  h1 {
    margin: 0;
    font-size: 0.76rem;
    line-height: 0.92rem;
    font-weight: 700;
    letter-spacing: -0.025em;
  }

  p {
    max-width: 9.6rem;
    margin: 0.16rem 0 0;
    font-size: 0.31rem;
    line-height: 0.42rem;
    color: rgba(255, 255, 255, 0.84);
    text-wrap: pretty;
  }

  .actions {
    margin-top: 0.36rem;
    display: flex;
    gap: 0.24rem;
  }

  .actions .btn:first-child {
    padding: 0 0.44rem;
  }

  .stores {
    position: absolute;
    right: var(--gutter);
    bottom: 4.88rem;
    width: 3.8rem;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }

  h2 {
    margin: 0;
    font-size: 0.25rem;
    line-height: 0.32rem;
    font-weight: 600;
    color: rgba(255, 255, 255, 0.78);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }

  li {
    display: flex;
    flex-direction: column;
  }

  .name {
    line-height: 0.36rem;
    font-weight: 600;
  }

  .status {
    font-size: 0.25rem;
    line-height: 0.32rem;
    font-weight: 500;
    color: rgba(255, 255, 255, 0.78);
  }

  .shelf {
    position: absolute;
    left: var(--gutter);
    bottom: 1.53rem;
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
