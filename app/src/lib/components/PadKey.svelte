<script lang="ts">
  import type { InputMode } from "$lib/input/gamepad-mapping";

  let { mode }: { mode: InputMode } = $props();

  const CROSS = "M8.1 8.1l7.8 7.8M15.9 8.1l-7.8 7.8";
  const LETTER_A = "M7.9 16.4L12 7l4.1 9.4M9.4 13.3h5.2";
</script>

<!-- The key that presses the button it sits in. -->
<svg aria-hidden="true" viewBox="0 0 24 24">
  <circle cx="12" cy="12" r="12" fill="currentColor" />
  <path d={mode === "xbox" ? LETTER_A : CROSS} fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
</svg>

<style>
  svg {
    flex: none;
    display: block;
    width: 0.24rem;
    height: 0.24rem;
  }
</style>
