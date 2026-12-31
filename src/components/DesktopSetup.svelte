<script lang="ts">
  import { onMount } from "svelte";
  import { bridge, checkQueue } from "$/utils/e16";
  import { locale, locales, tr } from "$/utils/i18n";
  import MdIcon from "./basic/MdIcon.svelte";

  let dialog: HTMLDialogElement;
  let step = $state(1);
  let busy = $state("");
  let error = $state("");
  let ready = $state(false);
  let version = $state("");
  let path = $state("");
  let result = $state("");
  let standalone = $state(false);

  async function run(action: "info" | "setup" | "check" | "update") {
    if (busy) return;
    busy = action;
    error = "";
    try {
      const [current, value] = await bridge!.core.invoke<[string, string]>("desktop_action", {
        action, tag: action === "update" ? result : "",
      });
      version = current;
      if (action === "info") path = value;
      else if (action === "setup") {
        ready = (await checkQueue())[1];
        window.dispatchEvent(new Event("ety-printed"));
      } else result = value;
    } catch (e) {
      error = String(e) || $tr("studio.unknown");
    } finally {
      busy = "";
    }
  }

  function finish() {
    localStorage.setItem("e16-setup-seen", "1");
    dialog.close();
  }

  function open() {
    step = 1;
    standalone = false;
    dialog.showModal();
    void run("info");
  }

  onMount(() => {
    if (!localStorage.getItem("e16-setup-seen")) open();
  });
</script>

<button class="btn btn-link text-secondary p-0" onclick={open}>
  <MdIcon icon="settings" /> {$tr("studio.setup")}
</button>
<dialog bind:this={dialog} aria-labelledby="setup-title" oncancel={(e) => { if (busy) e.preventDefault(); }}
  onclose={() => localStorage.setItem("e16-setup-seen", "1")}>
  <header>
    <strong>Etykieciara E16 {version}</strong>
    <select aria-label="Language" bind:value={$locale} class="form-select form-select-sm w-auto">
      {#each Object.entries(locales) as [key, name] (key)}
        <option value={key}>{name}</option>
      {/each}
    </select>
  </header>
  <div class="steps"><span></span><span class:on={step === 2}></span></div>
  <h2 id="setup-title">{step} / 2 · {step === 1 ? $tr("studio.printer") : "AppImage"}</h2>
  {#if step === 1}
    <p>{$tr("studio.intro")}</p>
    {#if ready}
      <p class="success" role="status">✓ {$tr("studio.done")}</p>
    {:else}
      <button class="btn btn-primary" disabled={!!busy} onclick={() => run("setup")}>
        <MdIcon icon="print" /> {$tr("studio.install")}
      </button>
    {/if}
  {:else}
    <p>{path ? $tr("studio.portable") : $tr("studio.managed")}</p>
    {#if path}<code>{path}</code>{/if}
    {#if result === "updated"}
      <p class="success" role="status">✓ {$tr("studio.restart")}</p>
    {:else}
      <button class="btn btn-primary" disabled={!!busy} onclick={() => run("check")}>{$tr("studio.check")}</button>
      {#if result === "current"}<p class="success" role="status">{$tr("studio.current")}</p>
      {:else if result}
        <p>{version} → {result}</p>
        {#if path}
          <label><input type="checkbox" bind:checked={standalone} /> {$tr("studio.standalone")}</label>
          <button class="btn btn-primary" disabled={!standalone || !!busy} onclick={() => run("update")}>{$tr("studio.replace")}</button>
        {/if}
      {/if}
    {/if}
    <small>{$tr("studio.release")} · https://github.com/mkacuba/Etykieciara-E16/releases/latest</small>
  {/if}
  {#if busy}<p role="status"><span class="spinner-border spinner-border-sm"></span>
    {busy === "setup" ? $tr("studio.wait") : $tr("studio.working")}</p>{/if}
  {#if error}<pre role="alert">{error}</pre>{/if}
  <footer>
    <button class="btn btn-secondary" disabled={!!busy} onclick={() => {
      if (step === 1) finish();
      else { step = 1; error = ""; }
    }}>{step === 1 ? $tr("studio.skip") : $tr("studio.back")}</button>
    <button class="btn btn-secondary" disabled={!!busy} onclick={() => {
      if (step === 2) finish();
      else { step = 2; error = ""; }
    }}>{step === 1 ? $tr("studio.next") : $tr("studio.finish")}</button>
  </footer>
</dialog>

<style>
  dialog { width:min(510px,94vw); max-height:90dvh; padding:24px; border:1px solid #554f49; border-radius:18px; background:#232220; color:#faf7f3; text-align:left; font-size:15px; }
  dialog::backdrop { background:#000a; }
  header,footer,.steps { display:flex; align-items:center; justify-content:space-between; gap:10px; flex-wrap:wrap; }
  .steps { margin:20px 0; }
  .steps span { flex:1; height:4px; background:#504b46; border-radius:2px; }
  .steps span:first-child,.steps .on { background:#ff9145; }
  h2 { font-size:21px; font-weight:650; }
  p,small { color:#dbd4cc; margin:14px 0; }
  small,code,label { display:block; margin:14px 0; overflow-wrap:anywhere; user-select:text; }
  code { color:#ffc398; }
  pre { color:#ffa49a; white-space:pre-wrap; overflow-wrap:anywhere; margin-top:16px; }
  .success { color:#62e1a8; }
  footer { margin-top:22px; border-top:1px solid #ffffff24; padding-top:16px; }
</style>
