<script lang="ts">
  import { grossView } from "$/utils/e16";
  import { tr } from "$/utils/i18n";
  let { refresh }: { refresh: () => void } = $props();

  function select(gross: boolean) {
    $grossView = gross;
    refresh();
  }
</script>

<div class="d-flex align-items-center justify-content-center gap-2 flex-wrap mb-2">
  <div class="btn-group btn-group-sm" role="group" aria-label="E16">
    {#each [true, false] as gross (gross)}
      <button type="button" class="btn btn-outline-primary" class:active={$grossView === gross}
        aria-pressed={$grossView === gross} onclick={() => select(gross)}>
        {gross ? $tr("e16.gross") : $tr("e16.net")}
      </button>
    {/each}
  </div>
  {#if $grossView}
    <small class="text-secondary">
      <span class="swatch"></span> {$tr("e16.edges")}
    </small>
  {/if}
</div>

<style>
  small { text-align:center; text-wrap:balance; }
  .swatch {
    display: inline-block;
    width: 0.85em;
    height: 0.85em;
    border-radius: 2px;
    background: #dceafb;
    border: 1px solid #90b8df;
  }
</style>
