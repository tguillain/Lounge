<script lang="ts" module>
  export type HintAction =
    | "navigate"
    | "up"
    | "down"
    | "confirm"
    | "back"
    | "options"
    | "search"
    | "menu"
    | "tabs"
    | "fullscreen"
    | "power";
  /** side: "end" puts the hint at the far right. dot: something new behind it. */
  export type Hint = { action: HintAction; label: string; side?: "end"; dot?: boolean };
</script>

<script lang="ts">
  import Icon from "./Icon.svelte";
  import type { InputMode } from "$lib/input/gamepad-mapping";

  type Glyph =
    | { kind: "shape"; path: string }
    | { kind: "text"; text: string }
    | { kind: "power" }
    | { kind: "logo"; path: string }
    | { kind: "dpad"; arm: "up" | "down" | "all" };

  const CROSS = "M6.5 6.5l11 11M17.5 6.5l-11 11";
  const CIRCLE = "M5.2 12a6.8 6.8 0 1 0 13.6 0a6.8 6.8 0 1 0-13.6 0";
  const TRIANGLE = "M12 5l7.4 12.8H4.6z";
  const SQUARE = "M6.4 6.4h11.2v11.2H6.4z";
  const BARS = "M6 8h12M6 12h12M6 16h12";

  const DPAD = "M10 3h4a1 1 0 0 1 1 1v5h5a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-5v5a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1v-5H4a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1h5V4a1 1 0 0 1 1-1z";
  const ARMS = { up: "M10 3h4a1 1 0 0 1 1 1v5H9V4a1 1 0 0 1 1-1z", down: "M9 15h6v5a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1z" };

  const dpad = (arm: "up" | "down" | "all"): Glyph => ({ kind: "dpad", arm });
  const shape = (path: string): Glyph => ({ kind: "shape", path });
  const text = (value: string): Glyph => ({ kind: "text", text: value });

  const GLYPHS: Record<InputMode, Partial<Record<HintAction, Glyph>>> = {
    playstation: {
      navigate: dpad("all"),
      up: dpad("up"),
      down: dpad("down"),
      confirm: shape(CROSS),
      back: shape(CIRCLE),
      options: shape(TRIANGLE),
      search: shape(SQUARE),
      menu: shape(BARS),
      tabs: text("L1 R1"),
      power: { kind: "logo", path: "M8.985 2.596v17.548l3.915 1.261V6.688c0-.69.304-1.151.794-.991.636.181.76.814.76 1.505v5.876c2.441 1.193 4.362-.002 4.362-3.153 0-3.237-1.126-4.675-4.438-5.827-1.307-.448-3.728-1.186-5.391-1.502h-.002zm4.656 16.242l6.296-2.275c.715-.258.826-.625.246-.818-.586-.192-1.637-.139-2.357.123l-4.205 1.499v-2.385l.24-.085s1.201-.42 2.913-.615c1.696-.18 3.785.029 5.437.661 1.848.601 2.041 1.472 1.576 2.072s-1.622 1.036-1.622 1.036l-8.544 3.107v-2.297l.02-.023zM1.808 18.6c-1.9-.545-2.214-1.668-1.352-2.321.801-.585 2.159-1.051 2.159-1.051l5.616-2.013v2.313L4.205 17c-.705.271-.825.632-.239.826.586.195 1.637.15 2.343-.12L8.247 17v2.074c-.12.03-.256.044-.39.073-1.939.331-3.996.196-6.038-.479l-.011-.068z" },
    },
    xbox: {
      navigate: dpad("all"),
      up: dpad("up"),
      down: dpad("down"),
      confirm: text("A"),
      back: text("B"),
      options: text("Y"),
      search: text("X"),
      menu: shape(BARS),
      tabs: text("LB RB"),
      power: text("Xbox"),
    },
    keyboard: {
      navigate: text("Arrows"),
      up: text("↑"),
      down: text("↓"),
      confirm: text("Enter"),
      back: text("Esc"),
      options: text("Right-click"),
      search: text("/"),
      menu: text("Tab"),
      tabs: text("Q E"),
      fullscreen: text("F11"),
      power: { kind: "power" },
    },
  };

  type Props = { hints: Hint[]; mode: InputMode; onPress?: (action: HintAction) => void };

  let { hints, mode, onPress }: Props = $props();

  const visible = $derived(
    hints.flatMap((hint) => {
      const glyph = GLYPHS[mode][hint.action];
      return glyph ? [{ ...hint, glyph }] : [];
    }),
  );
  const groups = $derived([visible.filter((hint) => hint.side !== "end"), visible.filter((hint) => hint.side === "end")]);
</script>

<footer class="hints" aria-label="Controls">
  {#each groups as group, side (side)}
    <!-- An empty group would still take its gap, and push the other off the margin. -->
    {#if group.length > 0}
    <div class="group" class:end={side === 1}>
      {#each group as hint (hint.action)}
        <!-- A hint is a button only when a click does what the pad's button does. -->
        {@const pressable = onPress !== undefined && hint.action !== "navigate" && hint.action !== "tabs"}
        <svelte:element
          this={pressable ? "button" : "span"}
          type={pressable ? "button" : undefined}
          role={pressable ? "button" : undefined}
          class="hint"
          class:main={hint.action === "confirm"}
          tabindex={pressable ? -1 : undefined}
          onmousedown={(event: MouseEvent) => event.preventDefault()}
          onclick={pressable ? () => onPress?.(hint.action) : undefined}
        >
          {#if hint.glyph.kind === "shape"}
            <span class="glyph"><svg aria-hidden="true" viewBox="0 0 24 24"><path d={hint.glyph.path} /></svg></span>
          {:else if hint.glyph.kind === "logo"}
            <span class="glyph"><svg class="logo" aria-label="PS" viewBox="0 0 24 24"><path d={hint.glyph.path} /></svg></span>
          {:else if hint.glyph.kind === "power"}
            <span class="glyph"><Icon name="power" size={14} /></span>
          {:else if hint.glyph.kind === "dpad"}
            <svg class="dpad" aria-hidden="true" viewBox="0 0 24 24">
              <path d={DPAD} fill-opacity={hint.glyph.arm === "all" ? 0.7 : 0.28} />
              {#if hint.glyph.arm !== "all"}
                <path d={ARMS[hint.glyph.arm]} />
              {/if}
            </svg>
          {:else}
            <span class="glyph" class:wide={hint.glyph.text.length > 1}>{hint.glyph.text}</span>
          {/if}
          <span>{hint.label}</span>
          {#if hint.dot}
            <span class="dot" aria-hidden="true"></span>
          {/if}
        </svelte:element>
      {/each}
    </div>
    {/if}
  {/each}
</footer>

<style>
  .hints {
    height: 0.24rem;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.24rem;
  }

  .group {
    display: flex;
    gap: 0.24rem;
  }

  .hint {
    padding: 0;
    border: 0;
    background: none;
    display: flex;
    align-items: center;
    gap: 0.084rem;
    font-size: 0.15rem;
    font-weight: 500;
    color: var(--text-secondary);
    white-space: nowrap;
  }

  button.hint {
    cursor: pointer;
  }

  .group.end {
    margin-left: auto;
  }

  .hint.main {
    font-weight: 600;
    color: var(--text);
  }

  .glyph {
    flex: none;
    min-width: 0.24rem;
    height: 0.24rem;
    border-radius: 0.12rem;
    background: rgba(255, 255, 255, 0.2);
    color: var(--text);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 0.138rem;
    font-weight: 600;
  }

  .glyph.wide {
    min-width: 0.336rem;
    padding: 0 0.072rem;
  }

  .glyph svg {
    width: 0.144rem;
    height: 0.144rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .glyph svg.logo {
    width: 0.165rem;
    height: 0.165rem;
    fill: currentColor;
    stroke: none;
  }

  .dpad {
    flex: none;
    width: 0.24rem;
    height: 0.24rem;
    fill: #fff;
  }

  .dot {
    width: 0.06rem;
    height: 0.06rem;
    border-radius: 50%;
    background: #fff;
  }
</style>
