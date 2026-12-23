<script lang="ts">
  import type { Friend } from "$lib/types";

  let { friend, size }: { friend: Friend; size: number } = $props();
</script>

<span class="avatar" aria-hidden="true" style:--size="{size / 100}rem">
  {#if friend.avatar}
    <img src={friend.avatar} alt="" />
  {:else}
    {friend.name.slice(0, 1).toUpperCase()}
  {/if}
</span>

<style>
  .avatar {
    flex: none;
    width: var(--size);
    height: var(--size);
    border-radius: 50%;
    overflow: hidden;
    background: linear-gradient(180deg, #6b6b71, #4a4a4f);
    color: #fff;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: max(0.23rem, calc(var(--size) * 0.41));
    font-weight: 600;
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
