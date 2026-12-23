<script lang="ts">
  import { downloadLabel } from "$lib/downloads";
  import type { Download } from "$lib/types";

  /** label: what to say over the artwork; a bar when there is a percentage. */
  let { download = null, label = null }: { download?: Download | null; label?: string | null } = $props();
</script>

<span class="progress">
  <span class="text">{label ?? (download ? downloadLabel(download) : "")}</span>
  {#if download && download.percent !== null}
    <span class="track" aria-hidden="true">
      <span class="bar" class:paused={download.state !== "downloading"} style:width="{download.percent}%"></span>
    </span>
  {/if}
</span>

<style>
  .progress {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    padding: 0.408rem 0.136rem 0.122rem;
    background: linear-gradient(0deg, rgba(0, 0, 0, 0.9), rgba(0, 0, 0, 0.6) 50%, rgba(0, 0, 0, 0));
    display: flex;
    flex-direction: column;
    gap: 0.068rem;
    text-align: left;
  }

  .text {
    font-size: 0.156rem;
    font-weight: 600;
    line-height: 0.19rem;
    font-variant-numeric: tabular-nums;
  }

  .track {
    display: block;
    height: 0.054rem;
    border-radius: 0.027rem;
    background: rgba(255, 255, 255, 0.35);
    overflow: hidden;
  }

  .bar {
    display: block;
    height: 100%;
    border-radius: 0.027rem;
    background: #fff;
    transition: width 0.6s var(--ease);
  }

  .bar.paused {
    background: rgba(255, 255, 255, 0.6);
  }
</style>
