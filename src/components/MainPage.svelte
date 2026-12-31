<script lang="ts">
  import DesktopSetup from "./DesktopSetup.svelte";
  import E16Connector from "./E16Connector.svelte";
  import { e16, web } from "$/utils/e16";
  import BrowserWarning from "$/components/basic/BrowserWarning.svelte";
  import LabelDesigner from "$/components/LabelDesigner.svelte";
  import PrinterConnector from "$/components/PrinterConnector.svelte";
  import { locale, locales, tr } from "$/utils/i18n";
  import DebugStuff from "$/components/dialogs/DebugStuff.svelte";
  import MdIcon from "$/components/basic/MdIcon.svelte";
  import AppPrompt from "$/components/dialogs/AppPrompt.svelte";
  import AppConfirm from "./dialogs/AppConfirm.svelte";

  // eslint-disable-next-line no-undef
  const appCommit = __APP_COMMIT__;
  // eslint-disable-next-line no-undef
  const appVersion = __APP_VERSION__;
  // eslint-disable-next-line no-undef
  const buildDate = __BUILD_DATE__;

  let designer: LabelDesigner;
  let debugStuffShow = $state<boolean>(false);
</script>

<div class="page-wrapper d-flex flex-column min-vh-100">
  <header class="mast">
    <h1><span class="mark-icon"><MdIcon icon="label" /></span><span>Etykieciara<small>{$tr("studio.brand")}</small></span></h1>
    <button class="templates" onclick={() => designer.openTemplates()}><MdIcon icon="folder_open" /> {$tr("studio.templates")}</button>
    <div class="printer">{#if e16}<E16Connector />{:else}<PrinterConnector />{/if}</div>
  </header>
  <div class="container-fluid flex-grow-1 studio">
    <div class="row">
      <div class="col">
        {#if !e16}<BrowserWarning />{/if}
      </div>
    </div>

    <div class="row">
      <div class="col">
        <LabelDesigner bind:this={designer} />
      </div>
    </div>
  </div>

  <div class="footer text-end text-secondary p-3">
    {#if !web}<DesktopSetup />{/if}
    <div>
      <select class="form-select form-select-sm text-secondary d-inline-block w-auto" bind:value={$locale}>
        {#each Object.entries(locales) as [key, name] (key)}
          <option value={key}>{name}</option>
        {/each}
      </select>
    </div>
    <div>
      {#if appVersion}
        <a class="text-secondary" href="https://github.com/mkacuba/Etykieciara-E16/releases/tag/{appVersion}">
          {appVersion}
        </a>
      {:else if appCommit}
        <a class="text-secondary" href="https://github.com/mkacuba/Etykieciara-E16/commit/{appCommit}">
          {appCommit.slice(0, 6)}
        </a>
      {/if}
      {$tr("main.built")}
      {buildDate}
    </div>
    <div>
      <a class="text-secondary" href="https://github.com/mkacuba/Etykieciara-E16">{$tr("main.code")}</a>
      <button class="text-secondary btn btn-link p-0" onclick={() => debugStuffShow = true}>
        <MdIcon icon="bug_report" />
      </button>
    </div>
  </div>
</div>

{#if debugStuffShow}
  <DebugStuff bind:show={debugStuffShow} />
{/if}

<AppPrompt />

<AppConfirm />

<style>
  .mast { display:flex; align-items:center; gap:12px; padding:10px 16px; background:#201f1e; border-bottom:1px solid #393733; }
  h1 { margin:0 auto 0 0; display:flex; gap:10px; align-items:center; font-size:17px; font-weight:750; letter-spacing:-0.03em; }
  small { display:block; font-size:12px; color:#b9b3ad; font-weight:400; letter-spacing:0; margin-top:2px; }
  .mark-icon { display:grid; place-items:center; background:#ff7849; color:#241408; width:36px; height:36px; border-radius:10px; }
  .templates { min-height:38px; font-size:13px; font-weight:600; color:inherit; border:1px solid #494540; border-radius:9px; background:#282623; padding:6px 12px; }
  .templates:hover { border-color:#ff7849; }
  .studio { padding:0; }
  .studio > .row { margin:0; }
  .studio > .row > .col { min-width:0; padding:0; }
  .footer { font-size:12px; border-top:1px solid #393733; display:flex; align-items:center; flex-wrap:wrap; gap:12px; justify-content:center; padding:8px!important; }
  @media(max-width:620px) {
    .mast { flex-wrap:wrap; padding:9px 10px; gap:6px; }
    h1 { font-size:15px; gap:6px; }
    small, .templates :global(.mdi) { display:none; }
    .mark-icon { width:28px; height:28px; }
    .templates { padding:5px 7px; font-size:12px; }
    .printer:has(:global(form)) { flex-basis:100%; }
    .printer :global(.device) { font-size:12px; padding:5px 7px; }
  }
  @media(max-width:375px) {
    .mark-icon {display:none;}
    .mast { padding:8px 6px; gap:4px; }
    h1 { font-size:13px; }
    .printer :global(.device),.templates { font-size:11px; padding:5px; }
  }
</style>
