<script lang="ts">
  import { placeholderArt } from "$lib/format";
  import { NETWORK_NAMES, isOnline, statusLine, type FriendsItem, type FriendsProblem } from "$lib/friends";
  import type { Friend, FriendNetwork } from "$lib/types";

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
      return "Try again";
    }
    if (item.kind === "connect" && !needsSetup) {
      return item.network === "steam" ? "Change key" : "Sign in again";
    }
    return item.kind === "connect" ? `Connect ${NETWORK_NAMES[item.network]}` : "";
  };

  const friendRows = $derived(items.flatMap((item, index) => (item.kind === "friend" ? [{ friend: item.friend, item, index }] : [])));
  const buttonsFor = (network: FriendNetwork) =>
    items.flatMap((item, index) => (item.kind !== "friend" && item.network === network ? [{ item, index }] : []));
</script>

<aside class="panel" aria-label="Friends">
  <div class="heading">
    <h2>Friends</h2>
    {#if !loading && !needsSetup}
      <span class="count">{onlineCount === 0 ? "Nobody online" : `${onlineCount} online`}</span>
    {/if}
  </div>

  {#if loading}
    <div class="skeleton" aria-busy="true" aria-label="Loading friends">
      {#each [0, 1, 2] as row (row)}
        <span class="skeleton-row"></span>
      {/each}
    </div>
  {:else if needsSetup}
    <p class="message">See which Steam and PlayStation friends are online, and jump into their Steam games.</p>
    <div class="buttons">
      {#each items as item, index (index)}
        <button type="button" class="action ghost" class:focused={index === focusedIndex} tabindex="-1" onclick={() => onActivate(item)}>
          {buttonLabel(item)}
        </button>
      {/each}
    </div>
  {:else}
    {#if friendRows.length === 0 && problems.length === 0}
      <p class="message">None of your friends are online right now.</p>
    {/if}
    {#if friendRows.length > 0}
      <ul>
        {#each friendRows as { friend, item, index } (friend.id)}
          <li
            class:focused={index === focusedIndex}
            class:offline={!isOnline(friend)}
            oncontextmenu={(event) => {
              event.preventDefault();
              onTogglePin(friend);
            }}
          >
            <span class="avatar" style:background={friend.avatar ? undefined : placeholderArt(friend.name)}>
              {#if friend.avatar}
                <img src={friend.avatar} alt="" />
              {:else}
                {friend.name.charAt(0)}
              {/if}
              <span class="presence {friend.presence}" aria-hidden="true"></span>
            </span>
            <span class="who">
              <span class="name">
                <span class="label">{friend.name}</span>
                {#if friend.network === "psn"}
                  <span class="network" title="PlayStation Network">PS</span>
                {/if}
                {#if pinned.has(friend.id)}
                  <svg class="pin" role="img" aria-label="Pinned" width="0.13rem" height="0.13rem" viewBox="0 0 24 24" fill="currentColor">
                    <path d="M16 3l5 5-2.5 1-3.5 3.5.5 5-1.5 1.5-4-4-5 5-1.5-1.5 5-5-4-4L6 8l5 .5L14.5 5z" />
                  </svg>
                {/if}
              </span>
              <span class="status {friend.presence}">{statusLine(friend)}</span>
            </span>
            {#if friend.joinUri}
              <button type="button" class="join" tabindex="-1" aria-label={`Join ${friend.name}`} onclick={() => onActivate(item)}>Join</button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#each problems as problem (problem.network)}
      <div class="problem" role="alert">
        <p><strong>{NETWORK_NAMES[problem.network]}</strong> · {problem.message}</p>
        <div class="buttons">
          {#each buttonsFor(problem.network) as { item, index } (index)}
            <button type="button" class="small ghost" class:focused={index === focusedIndex} tabindex="-1" onclick={() => onActivate(item)}>
              {buttonLabel(item)}
            </button>
          {/each}
        </div>
      </div>
    {/each}
  {/if}
</aside>

<style>
  .panel {
    flex: 0 0 3.4rem;
    padding: 0.2rem;
    border-radius: 0.24rem;
    background: rgba(20, 20, 24, 0.72);
    border: 0.01rem solid rgba(255, 255, 255, 0.12);
    box-shadow: 0 0.24rem 0.6rem rgba(0, 0, 0, 0.4);
    display: flex;
    flex-direction: column;
    gap: 0.14rem;
    transition: box-shadow 0.2s ease;
  }


  .heading {
    display: flex;
    align-items: center;
  }

  h2 {
    margin: 0;
    font-size: 0.17rem;
    font-weight: 600;
  }

  .count {
    margin-left: auto;
    font-size: 0.14rem;
    color: var(--text-tertiary);
  }

  .message {
    margin: 0;
    font-size: 0.14rem;
    line-height: 1.45;
    color: var(--text-secondary);
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 0.08rem;
  }

  .action {
    height: 0.44rem;
    padding: 0 0.18rem;
    border: 0;
    border-radius: 9.99rem;
    background: var(--text);
    color: var(--bg);
    font-size: 0.14rem;
    font-weight: 600;
    cursor: pointer;
  }

  .action.ghost,
  .small.ghost {
    background: rgba(255, 255, 255, 0.1);
    color: var(--text);
  }

  .action.focused,
  .small.focused {
    background: var(--text);
    color: var(--bg);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.04rem;
  }

  li {
    display: flex;
    align-items: center;
    gap: 0.12rem;
    min-height: 0.56rem;
    padding: 0.06rem 0.08rem;
    margin: 0 -0.08rem;
    border-radius: 0.14rem;
    transition: background 0.15s ease;
  }

  li.focused {
    background: rgba(255, 255, 255, 0.12);
    box-shadow: inset 0 0 0 0.02rem var(--text);
  }

  li.offline .avatar {
    opacity: 0.5;
  }

  .avatar {
    position: relative;
    flex: 0 0 auto;
    width: 0.4rem;
    height: 0.4rem;
    border-radius: 9.99rem;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 0.15rem;
    font-weight: 700;
  }

  .avatar img {
    width: 100%;
    height: 100%;
    border-radius: 9.99rem;
    object-fit: cover;
  }

  .presence {
    position: absolute;
    right: -0.02rem;
    bottom: -0.02rem;
    width: 0.13rem;
    height: 0.13rem;
    border-radius: 9.99rem;
    border: 0.025rem solid #1c1c20;
    background: var(--line);
  }

  .presence.in-game {
    background: var(--live);
  }

  .presence.online {
    background: #64d2ff;
  }

  .presence.offline {
    display: none;
  }

  .who {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.02rem;
  }

  .name {
    display: flex;
    align-items: center;
    gap: 0.06rem;
    min-width: 0;
    font-size: 0.15rem;
    font-weight: 600;
  }

  .label {
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .network {
    flex-shrink: 0;
    padding: 0.01rem 0.05rem;
    border-radius: 0.05rem;
    background: rgba(0, 112, 209, 0.35);
    color: #9cc8ff;
    font-size: 0.1rem;
    font-weight: 700;
    letter-spacing: 0.04em;
  }

  .pin {
    flex-shrink: 0;
    color: #ffd60a;
  }

  .status {
    font-size: 0.13rem;
    color: var(--text-tertiary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .status.in-game {
    color: var(--live-text);
  }

  .join {
    height: 0.4rem;
    padding: 0 0.16rem;
    border: 0;
    border-radius: 9.99rem;
    background: var(--text);
    color: var(--bg);
    font-size: 0.13rem;
    font-weight: 600;
    cursor: pointer;
  }

  .problem {
    display: flex;
    flex-direction: column;
    gap: 0.08rem;
    padding: 0.12rem;
    border-radius: 0.14rem;
    background: rgba(255, 69, 58, 0.1);
    border: 0.01rem solid rgba(255, 69, 58, 0.25);
  }

  .problem p {
    margin: 0;
    font-size: 0.13rem;
    line-height: 1.4;
    color: var(--text-secondary);
  }

  .problem strong {
    color: var(--text);
  }

  .small {
    height: 0.32rem;
    padding: 0 0.14rem;
    border: 0;
    border-radius: 9.99rem;
    background: var(--text);
    color: var(--bg);
    font-size: 0.13rem;
    font-weight: 600;
    cursor: pointer;
  }

  .skeleton {
    display: flex;
    flex-direction: column;
    gap: 0.12rem;
  }

  .skeleton-row {
    height: 0.44rem;
    border-radius: 0.12rem;
    background: rgba(255, 255, 255, 0.06);
    animation: pulse 1.4s ease-in-out infinite;
  }

  @keyframes pulse {
    50% {
      opacity: 0.5;
    }
  }
</style>
