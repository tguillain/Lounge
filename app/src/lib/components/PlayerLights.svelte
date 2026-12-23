<script lang="ts">
  import { playerLights } from "$lib/controllers";

  let { player }: { player: number } = $props();
</script>

<!-- The five white lights of the DualSense, as the controller itself shows them. -->
<span aria-hidden="true">
  {#each playerLights(player) as lit, index (index)}
    <i class:lit></i>
  {/each}
</span>

<style>
  span {
    display: flex;
    gap: 0.03rem;
  }

  i {
    width: 0.05rem;
    height: 0.05rem;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.24);
  }

  i.lit {
    background: #fff;
    box-shadow: 0 0 0.05rem rgba(255, 255, 255, 0.8);
  }
</style>
