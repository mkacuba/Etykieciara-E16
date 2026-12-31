<script lang="ts">
  import type { ExportedLabelTemplate } from "$/types";
  import { tr } from "$/utils/i18n";
  import MdIcon from "$/components/basic/MdIcon.svelte";
  interface Props {
    onItemClicked: (index: number) => void;
    onItemDelete: (index: number) => void;
    onItemExport: (index: number) => void;
    labels: ExportedLabelTemplate[];
    selectedIndex?: number;
    class?: string;
  }

  let {
    class: className = "",
    onItemClicked,
    onItemDelete,
    onItemExport,
    labels,
    selectedIndex = -1,
  }: Props = $props();

  let deleting = $state<ExportedLabelTemplate>();
</script>

<div class="templates {className}">
  {#each labels as item, idx (item)}
    <div class:active={idx === selectedIndex}>
      <button class="select" aria-pressed={idx === selectedIndex} onclick={() => onItemClicked(idx)}>
        {#if item.thumbnailBase64}<img src={item.thumbnailBase64} alt="" />{/if}
        <span>{item.title || "#" + (idx + 1)}</span>
      </button>
      {#if deleting === item}
        <button class="confirm" onclick={() => {deleting = undefined; onItemDelete(idx);}}>{$tr("params.label.delete.confirm")}</button>
        <button aria-label={$tr("params.label.delete.cancel")} onclick={() => deleting = undefined}><MdIcon icon="close" /></button>
      {:else}
        <button aria-label={$tr("params.saved_labels.save.json")} title="JSON" onclick={() => onItemExport(idx)}><MdIcon icon="download" /></button>
        <button aria-label={$tr("params.label.delete")} onclick={() => deleting = item}><MdIcon icon="delete" /></button>
      {/if}
    </div>
  {:else}
    <p>Nadaj projektowi tytuł i wybierz „Zapisz” lub zaimportuj szablon z pliku JSON.</p>
  {/each}
</div>

<style>
  .templates { min-height:84px; max-height:35dvh; overflow:auto; margin:12px 0; }
  p { color:#bdb6af; font-size:14px; padding:12px; }
  .templates > div { display:flex; align-items:center; background:#282623; border:1px solid #47433f; border-radius:8px; padding:5px; margin-bottom:5px; }
  .templates > .active { border-color:#ff7849; background:#46362c; }
  button { background:none; border:none; color:inherit; font-size:14px; border-radius:5px; min-width:40px; min-height:40px; }
  button:hover { background:#ffffff12; }
  .select { display:flex; align-items:center; flex:1; min-width:0; gap:10px; }
  span { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  img { width:32%; height:42px; max-width:160px; object-fit:contain; }
  .confirm { color:#ff9186; }
</style>
