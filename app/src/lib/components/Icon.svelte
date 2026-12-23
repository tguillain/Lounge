<script lang="ts" module>
  /** The line icons of the interface, all drawn on the same 24-unit grid. */
  const PATHS = {
    gamepad:
      "M7.6 6.5h8.8a4.6 4.6 0 0 1 4.5 3.7l1 5a2.5 2.5 0 0 1-4.5 1.9L15.6 15H8.4l-1.8 2.1a2.5 2.5 0 0 1-4.5-1.9l1-5a4.6 4.6 0 0 1 4.5-3.7zM8 9.3v3M6.5 10.8h3M15.3 10.8h.01M17.6 10.8h.01",
    trophy: "M7 4h10v5a5 5 0 0 1-10 0zM17 5.5h3V7a3 3 0 0 1-3 3M7 5.5H4V7a3 3 0 0 0 3 3M12 14v4M8 20.5h8",
    folder: "M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
    more: "M5 12h.01M12 12h.01M19 12h.01",
    search: "M4.5 11a6.5 6.5 0 1 0 13 0a6.5 6.5 0 1 0-13 0M20 20l-4.2-4.2",
    check: "M5 12.5l4.5 4.5L19 7.5",
    chevron: "M9.5 5.5L16 12l-6.5 6.5",
    speaker: "M4 9.5v5h3.5L12 18.5v-13L7.5 9.5zM15.5 9a4.5 4.5 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11",
    muted: "M4 9.5v5h3.5L12 18.5v-13L7.5 9.5zM16 9.5l5 5M21 9.5l-5 5",
    display: "M5 5h14a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM8 20.5h8",
    headphones: "M4 15v-3a8 8 0 0 1 16 0v3M4.6 14h1.8a1.6 1.6 0 0 1 1.6 1.6v3.8A1.6 1.6 0 0 1 6.4 21H4.6A1.6 1.6 0 0 1 3 19.4v-3.8A1.6 1.6 0 0 1 4.6 14zM17.6 14h1.8a1.6 1.6 0 0 1 1.6 1.6v3.8a1.6 1.6 0 0 1-1.6 1.6h-1.8a1.6 1.6 0 0 1-1.6-1.6v-3.8a1.6 1.6 0 0 1 1.6-1.6z",
    speakers: "M8.5 3h7A2.5 2.5 0 0 1 18 5.5v13a2.5 2.5 0 0 1-2.5 2.5h-7A2.5 2.5 0 0 1 6 18.5v-13A2.5 2.5 0 0 1 8.5 3zM9 14a3 3 0 1 0 6 0a3 3 0 1 0-6 0M12 7.5h.01",
    settings:
      "M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z",
    moon: "M20 14.2A8.3 8.3 0 0 1 9.8 4a8.3 8.3 0 1 0 10.2 10.2z",
    restart: "M20 12a8 8 0 1 1-2.6-5.9M20 3.5v4.6h-4.6",
    power: "M12 3.5v8M6.6 7a8 8 0 1 0 10.8 0",
    players: "M6 8a3 3 0 1 0 6 0a3 3 0 1 0-6 0M3 20a6 6 0 0 1 12 0M14.5 9a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0M16 14.5a5 5 0 0 1 5 5.5",
    sliders: "M4 7h10M18 7h2M4 17h4M12 17h8M14 7a2 2 0 1 0 4 0a2 2 0 1 0-4 0M8 17a2 2 0 1 0 4 0a2 2 0 1 0-4 0",
    download: "M12 4v11M7 10l5 5 5-5M5 20h14",
    external: "M7 17L17 7M8 7h9v9",
    close: "M6 6l12 12M18 6L6 18",
    hide: "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6zM4.5 4.5l15 15",
    show: "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6zM9.5 12a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0",
    pin: "M15.5 4l4.5 4.5-2.5 1-3 3 .4 4.5-1.4 1.4L5.6 10.5 7 9.1l4.5.4 3-3zM9 15l-5 5",
    flame: "M12 3c1 4 5 5 5 10.500a5 5 0 0 1-10 0c0-2.500 1.200-4 2.500-5 .300 2 1.500 3 2.500 3-1-3 0-6 0-8.500z",
  } as const;

  export type IconName = keyof typeof PATHS | "play";
</script>

<script lang="ts">
  let { name, size }: { name: IconName; size: number } = $props();
</script>

<!-- size is in mockup pixels -->
<svg aria-hidden="true" viewBox="0 0 24 24" style:width="{size / 100}rem" style:height="{size / 100}rem">
  {#if name === "play"}
    <path class="solid" d="M6 3.8v16.4a1 1 0 0 0 1.5.9l13.2-8.2a1 1 0 0 0 0-1.8L7.5 2.9A1 1 0 0 0 6 3.8z" />
  {:else}
    <path class:heavy={name === "more"} d={PATHS[name]} />
  {/if}
</svg>

<style>
  svg {
    flex: none;
    display: block;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .solid {
    fill: currentColor;
    stroke: none;
  }

  .heavy {
    stroke-width: 3;
  }
</style>
