<script lang="ts">
  import { pollDelayMs } from "$/utils/e16-polling";
  import { onMount } from "svelte";
  import { cancelJobs, checkQueue, queueReady, needsKey, web, type QueueSnapshot } from "$/utils/e16";
  import MdIcon from "./basic/MdIcon.svelte";

  import { tr } from "$/utils/i18n";
  const labels: Record<string,string> = $derived({
    ready:$tr("studio.ready"), offline:"Offline", busy:$tr("studio.busy"), warning:$tr("studio.warning"),
    stopped:$tr("studio.stopped"), unknown:$tr("studio.unknown"), proof:web ? "Test" : "PDF",
  });
  let key = $state("");
  let checking = $state(false);
  let removing = $state(false);
  let error = $state("");
  let failure = $state("");
  let status = $state("unknown");
  let jobs = $state<QueueSnapshot[2]>([]);
  let pending = $state<number[]>([]);
  let panel: HTMLDialogElement;
  let repeat = false;
  let visible = $state(!document.hidden);
  const canPoll = $derived(visible && !$needsKey && !removing && !pending.length);

  $effect(() => {
    if (!canPoll || checking) return;
    const delay = pollDelayMs(status, jobs.some((job) => job[2]));
    const timer = window.setTimeout(refresh, delay);
    return () => window.clearTimeout(timer);
  });

  async function refresh() {
    if (!canPoll) return;
    if (checking) { repeat = true; return; }
    checking = true;
    try {
      const result = await checkQueue();
      status = result[0];
      jobs = result[2];
      error = "";
    } catch (e) {
      status = "unknown";
      queueReady.set(false);
      jobs = [];
      error = e instanceof Error ? e.message : String(e);
    } finally {
      checking = false;
      if (repeat) { repeat = false; void refresh(); }
    }
  }

  async function remove(ids: number[]) {
    pending = [];
    removing = true;
    failure = "";
    try { await cancelJobs(ids); }
    catch (e) { failure = e instanceof Error ? e.message : String(e); }
    finally { removing = false; void refresh(); }
  }

  onMount(() => {
    const update = () => {
      visible = !document.hidden;
      void refresh();
    };
    update();
    window.addEventListener("ety-printed", update);
    document.addEventListener("visibilitychange", update);
    return () => {
      window.removeEventListener("ety-printed", update);
      document.removeEventListener("visibilitychange", update);
    };
  });
</script>

<button class="device" data-state={status} onclick={() => {panel.showModal(); void refresh();}} title={$tr("studio.status")}>
  <i></i> E16 · {labels[status]} <span><MdIcon icon="print" /> {error ? "–" : jobs.length}</span>
</button>
{#if $needsKey}
  <form class="input-group input-group-sm mt-2" onsubmit={(e) => {
    e.preventDefault();
    localStorage.setItem("ety-key", key.trim());
    key = "";
    void refresh();
  }}>
    <input class="form-control" type="password" placeholder={$tr("studio.key")} autocomplete="off" bind:value={key} required />
    <button class="btn btn-primary" disabled={checking}>{$tr("studio.connect")}</button>
  </form>
{/if}

<dialog bind:this={panel} aria-label={$tr("studio.queue")} onclose={() => {failure = ""; pending = [];}}>
  <header><strong>Katasymbol E16</strong><button class="btn-close" aria-label={$tr("studio.close")} onclick={() => panel.close()}></button></header>
  <div data-state={status} aria-live="polite"><i></i> {labels[status]} · {$tr("studio.cups")} ({jobs.length})</div>
  {#if pending.length}
    <p>{pending.length === 1 ? $tr("studio.one") + pending[0] + "?" :
      $tr("studio.many") + pending.length + $tr("studio.others")}</p>
    <footer>
      <button class="btn btn-secondary" onclick={() => pending = []}>{$tr("studio.back")}</button>
      <button class="btn btn-danger" onclick={() => remove(pending)}>{$tr("studio.confirm")}</button>
    </footer>
  {:else}
  {#if error}<p role="alert">{error === "E16_KEY" ? $tr("studio.keyHint") : error}</p>
  {:else}
    {#if !$queueReady}<p>{$tr("studio.paused")}</p>{/if}
    {#each jobs as [id, owner, active] (id)}
      <div class="job">
        <span>#{id} · {owner}</span><small>{active ? $tr("studio.active") : $tr("studio.pending")}</small>
        <button class="btn btn-outline-danger" aria-label={$tr("studio.cancel") + id} disabled={removing} onclick={() => pending = [id]}><MdIcon icon="delete" /></button>
      </div>
    {:else}<p>{$tr("studio.emptyQueue")}</p>{/each}
  {/if}
  {#if failure}<p class="text-danger" role="alert">{failure}</p>{/if}
  <footer>
    <button class="btn btn-sm btn-secondary" disabled={checking || removing} onclick={refresh}><MdIcon icon="refresh" /> {$tr("studio.refresh")}</button>
    <button class="btn btn-sm btn-outline-danger" disabled={!jobs.length || removing} onclick={() => pending = jobs.map(j => j[0])}>{$tr("studio.clear")}</button>
  </footer>
  {/if}
</dialog>

<style>
  [data-state] { --ink:#c2bdb8; color:var(--ink); }
  [data-state=ready] { --ink:#62e1a8; }
  [data-state=busy] { --ink:#74bdff; }
  [data-state=offline] { --ink:#ff8279; }
  [data-state=warning], [data-state=stopped] { --ink:#ffae64; }
  i { display:inline-block; width:8px; height:8px; background:var(--ink); border-radius:50%; margin-right:4px; }
  .device { display:flex; align-items:center; gap:5px; font-size:13px; font-weight:600; border:1px solid color-mix(in srgb,var(--ink) 44%,transparent); background:color-mix(in srgb,var(--ink) 8%,transparent); border-radius:9px; padding:7px 12px; min-height:38px; }
  .device span { padding-left:9px; margin-left:5px; border-left:1px solid #ffffff38; }
  dialog { background:#232220; color:#faf7f3; width:min(440px,95vw); max-height:85dvh; padding:18px; border:1px solid #47433d; border-radius:14px; font-size:14px; }
  dialog::backdrop { background:#0009; }
  header,footer,.job {display:flex; align-items:center; justify-content:space-between; gap:8px; flex-wrap:wrap; }
  .btn-outline-danger { color:#ff9489; border-color:#a75146; }
  .btn-outline-danger:hover { color:white; }
  header { margin-bottom:12px; font-size:18px; }
  p,.job,footer { margin:16px 0 0; border-top:1px solid #ffffff20; padding-top:14px; overflow-wrap:anywhere; }
  .job span { flex:1; min-width:0; }
  small,p { color:#c8c3bc; }
</style>
