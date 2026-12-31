<script lang="ts">
  import Modal from "bootstrap/js/dist/modal";
  import { onDestroy, onMount, type Snippet } from "svelte";

  interface Props {
    inline?: boolean;
    show?: boolean;
    title: string;
    onClose?: () => void;
    onShow?: () => void;
    children: Snippet;
    footer?: Snippet;
    noBody?: boolean;
    noCloseButton?: boolean;
    size?: "sm" | "lg" | "xl";
  }

  let { inline = false, show = $bindable(true), title, onClose, onShow, children, footer, noBody, size, noCloseButton }: Props = $props();

  let modalEl = $state<HTMLElement>()!;
  let modal: Modal | null = null;

  const handleHide = () => {
    if (document.activeElement instanceof HTMLElement) {
      document.activeElement.blur();
    }
  };

  const handleHidden = () => {
    show = false;
    onClose?.();
  };

  const handleShown = () => {
    onShow?.();
  };

  onMount(() => {
    if (inline) return;
    modal = new Modal(modalEl);

    modalEl.addEventListener("shown.bs.modal", handleShown);
    modalEl.addEventListener("hide.bs.modal", handleHide);
    modalEl.addEventListener("hidden.bs.modal", handleHidden);

    if (show) {
      modal.show();
    }
  });

  $effect(() => {
    if (!modal) return;

    if (show) {
      modal.show();
    } else {
      modal.hide();
    }
  });

  onDestroy(() => {
    if (inline) return;
    modalEl.removeEventListener("shown.bs.modal", handleShown);
    modalEl.removeEventListener("hide.bs.modal", handleHide);
    modalEl.removeEventListener("hidden.bs.modal", handleHidden);

    modal?.dispose();
    modal = null;
  });

  export function hide() {
    if (inline) onClose?.();
    else modal?.hide();
  }
</script>

{#if inline}
  <section class="inline-print">
    {@render children()}
    {#if footer}<div class="print-options">{@render footer()}</div>{/if}
  </section>
{:else}
<div
  bind:this={modalEl}
  class="modal fade"
  class:nobody={noBody}
  class:modal-sm={size === "sm"}
  class:modal-lg={size === "lg"}
  class:modal-xl={size === "xl"}
  tabindex="-1"
  aria-hidden="true">
  <div class="modal-dialog modal-dialog-centered">
    <div class="modal-content">
      <div class="modal-header">
        <h1 class="modal-title fs-5">{title}</h1>
        {#if !noCloseButton}
          <button aria-label="Dismiss" type="button" class="btn-close" data-bs-dismiss="modal"></button>
        {/if}
      </div>

      {#if !noBody}
        <div class="modal-body">
          {@render children()}
        </div>
      {/if}

      {#if footer}
        <div class="modal-footer">
          {@render footer()}
        </div>
      {/if}
    </div>
  </div>
</div>

{/if}

<style>
  .print-options {
    display:flex; flex-wrap:wrap; gap:10px; max-width:860px; margin:18px auto;
    border:1px solid #3f3c38; border-radius:14px; padding:16px; background:#21201f;
  }
  @media(max-width:600px) {
    .print-options { padding:9px; }
    .print-options :global(.input-group) { flex-wrap:wrap !important; }
    .print-options :global(.input-group-text) { white-space:normal; }
    .print-options :global(label:has(select) .input-group-text) { width:100%; }
    .print-options :global(input), .print-options :global(select) { min-width:64px; }
  }
  .modal.nobody .modal-header {
    border-bottom: none;
  }

  .modal.nobody .modal-footer {
    border-top: none;
  }
</style>
