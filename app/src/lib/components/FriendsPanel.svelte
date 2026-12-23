<script lang="ts">
  import Avatar from "./Avatar.svelte";
  import Icon from "./Icon.svelte";
  import { NETWORK_NAMES, isOnline, statusLine, type FriendsItem, type FriendsProblem } from "$lib/friends";
  import type { Friend } from "$lib/types";

  type Props = {
    items: FriendsItem[];
    onlineCount: number;
    pinned: ReadonlySet<string>;
    loading: boolean;
    needsSetup: boolean;
    problems: FriendsProblem[];
    focusedIndex: number | null;
    onActivate: (item: FriendsItem) => void;
    onTogglePin: (friend: Friend) => void;
  };

  let { items, onlineCount, pinned, loading, needsSetup, problems, focusedIndex, onActivate, onTogglePin }: Props = $props();

  const buttonLabel = (item: FriendsItem): string => {
    if (item.kind === "retry") {
      return "Try Again";
    }
    if (item.kind === "connect" && !needsSetup) {
      return item.network === "steam" ? "Change Key" : "Sign In Again";
    }
    return item.kind === "connect" ? `Connect ${NETWORK_NAMES[item.network]}` : "";
  };

  const indexed = $derived(items.map((item, index) => ({ item, index })));
  const friendRows = $derived(indexed.flatMap(({ item, index }) => (item.kind === "friend" ? [{ friend: item.friend, index }] : [])));
  const buttons = $derived(indexed.filter(({ item }) => item.kind !== "friend"));
  const heading = $derived(
    loading ? "Looking for friends…" : needsSetup ? "Friends" : onlineCount === 0 ? "Nobody online" : `${onlineCount} ${onlineCount === 1 ? "friend" : "friends"} online`,
  );
</script>

<section class="friends" aria-label="Friends">
  <h2>{heading}</h2>

  {#if needsSetup}
    <p class="message">See which Steam and PlayStation friends are online, and join their Steam games.</p>
  {/if}

  {#if friendRows.length > 0}
    <ul>
      {#each friendRows as { friend, index } (friend.id)}
        <li>
          <button
            type="button"
            class="friend"
            class:focused={index === focusedIndex}
            class:offline={!isOnline(friend)}
            tabindex="-1"
            onclick={() => onActivate(items[index])}
            oncontextmenu={(event) => {
              event.preventDefault();
              onTogglePin(friend);
            }}
          >
            <Avatar {friend} size={60} />
            <span class="who">
              <span class="name">
                <span class="label">{friend.name}</span>
                {#if friend.network === "psn"}
                  <span class="network" title="PlayStation Network">PSN</span>
                {/if}
                {#if pinned.has(friend.id)}
                  <span class="pin" role="img" aria-label="Pinned"><Icon name="pin" size={24} /></span>
                {/if}
              </span>
              <span class="status">{statusLine(friend)}</span>
            </span>
            {#if friend.joinUri}
              <span class="join">Join</span>
            {/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  {#each problems as problem (problem.network)}
    <p class="message" role="alert">{NETWORK_NAMES[problem.network]}: {problem.message}</p>
  {/each}

  {#if buttons.length > 0}
    <div class="buttons">
      {#each buttons as { item, index } (index)}
        <button type="button" class="btn" class:focused={index === focusedIndex} tabindex="-1" onclick={() => onActivate(item)}>
          {buttonLabel(item)}
        </button>
      {/each}
    </div>
  {/if}
</section>

<style>
  .friends {
    position: absolute;
    right: var(--gutter);
    bottom: 4.88rem;
    width: 3.8rem;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    gap: 0.16rem;
  }

  h2 {
    margin: 0;
    font-size: 0.25rem;
    line-height: 0.32rem;
    font-weight: 600;
    color: var(--text-secondary);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.16rem;
  }

  /* The focused row's white fill reaches past the column, so the avatars stay
     in line with the heading. */
  .friend {
    width: calc(100% + 0.28rem);
    height: 0.68rem;
    margin: 0 -0.14rem;
    padding: 0 0.14rem 0 0.14rem;
    border: 0;
    border-radius: 0.34rem;
    background: transparent;
    display: flex;
    align-items: center;
    gap: 0.2rem;
    text-align: left;
    cursor: pointer;
    transition:
      background-color 0.16s ease,
      color 0.16s ease,
      box-shadow 0.28s ease;
  }

  .friend.focused {
    background: #fff;
    color: var(--bg);
    box-shadow:
      0 0 0 0.04rem #fff,
      0 0 0.9rem 0.14rem rgba(var(--glow), 0.34);
  }

  .offline {
    opacity: 0.6;
  }

  .offline.focused {
    opacity: 1;
  }

  .who {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .name {
    display: flex;
    align-items: center;
    gap: 0.1rem;
    min-width: 0;
    font-size: 0.29rem;
    line-height: 0.36rem;
    font-weight: 600;
  }

  .label,
  .status {
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .network {
    font-size: 0.23rem;
    font-weight: 500;
    opacity: 0.7;
  }

  .pin {
    display: flex;
    opacity: 0.8;
  }

  .status {
    font-size: 0.25rem;
    line-height: 0.32rem;
    font-weight: 500;
    color: var(--text-secondary);
  }

  .focused .status {
    color: rgba(11, 11, 13, 0.72);
  }

  .join {
    font-size: 0.25rem;
    font-weight: 600;
  }

  .message {
    margin: 0;
    font-size: 0.25rem;
    line-height: 0.34rem;
    color: var(--text-secondary);
  }

  .buttons {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.16rem;
  }
</style>
