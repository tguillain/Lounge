<script lang="ts">
  import { currentOutputLabel } from "$lib/audio";
  import type { QuickItem } from "$lib/quick-menu";
  import type { AudioOutput, Volume } from "$lib/types";
  import Icon, { type IconName } from "./Icon.svelte";

  type Props = {
    outputs: AudioOutput[] | null;
    volume: Volume | null;
    focused: QuickItem | null;
    busy?: boolean;
    onFocus: (item: QuickItem) => void;
    onActivate: (item: QuickItem) => void;
    onVolume: (level: number) => void;
  };

  let { outputs, volume, focused, busy = false, onFocus, onActivate, onVolume }: Props = $props();

  const soundOn = $derived(volume ? !volume.muted : true);
  const outputLabel = $derived(currentOutputLabel(outputs) ?? "…");
  const kind = $derived(outputs?.find((output) => output.current)?.kind);
  const outputIcon = $derived<IconName>(
    kind === "headphones" || kind === "headset" || kind === "controller" ? "headphones" : kind === "display" ? "display" : "speakers",
  );
</script>

<section class="block" aria-label="Sound">
  <div class="two">
    <button
      type="button"
      class="tile"
      class:on={soundOn}
      class:focused={focused === "sound"}
      aria-pressed={soundOn}
      disabled={busy || !volume}
      onpointerenter={() => onFocus("sound")}
      onclick={() => onActivate("sound")}
    >
      <Icon name={soundOn ? "speaker" : "muted"} size={22} />
      <span class="text"><b>Sound</b><small>{soundOn ? "On" : "Muted"}</small></span>
    </button>
    <button
      type="button"
      class="tile"
      class:focused={focused === "output"}
      aria-label="Sound output: {outputLabel}"
      disabled={busy}
      onpointerenter={() => onFocus("output")}
      onclick={() => onActivate("output")}
    >
      <Icon name={outputIcon} size={22} />
      <span class="text"><b>Output</b><small class="ellipsis">{outputLabel}</small></span>
    </button>
  </div>
  <div class="volume" class:held={focused === "volume"} class:muted={!soundOn} role="presentation" onpointerenter={() => onFocus("volume")}>
    <Icon name={soundOn ? "speaker" : "muted"} size={18} />
    <input
      type="range"
      min="0"
      max="100"
      step="1"
      tabindex="-1"
      aria-label="Volume"
      value={volume?.level ?? 0}
      disabled={!volume}
      style:--level="{volume?.level ?? 0}%"
      onchange={(event) => onVolume(Number(event.currentTarget.value))}
    />
    <small>{volume ? `${volume.level}%` : "…"}</small>
  </div>
</section>

<style>
  .tile {
    min-width: 0;
    height: 0.68rem;
    padding: 0 0.16rem;
    display: flex;
    align-items: center;
    gap: 0.12rem;
    text-align: left;
  }

  .text {
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.25;
  }

  b {
    font-size: 0.15rem;
    font-weight: 700;
  }

  .volume {
    height: 0.27rem;
    padding: 0 0.06rem;
    border-radius: 0.12rem;
    display: flex;
    align-items: center;
    gap: 0.12rem;
  }

  .volume.held {
    background: rgba(255, 255, 255, 0.14);
    box-shadow: 0 0 0 0.04rem rgba(255, 255, 255, 0.14);
  }

  .volume small {
    width: 0.34rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  input {
    flex: 1;
    min-width: 0;
    height: 0.2rem;
    margin: 0;
    appearance: none;
    background: none;
    cursor: pointer;
  }

  input::-webkit-slider-runnable-track {
    height: 0.06rem;
    border-radius: 0.03rem;
    background: linear-gradient(90deg, var(--text) var(--level), rgba(255, 255, 255, 0.16) var(--level));
  }

  input::-webkit-slider-thumb {
    appearance: none;
    width: 0.2rem;
    height: 0.2rem;
    margin-top: -0.07rem;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 0.02rem 0.06rem rgba(0, 0, 0, 0.4);
  }

  .muted input {
    opacity: 0.45;
  }
</style>
