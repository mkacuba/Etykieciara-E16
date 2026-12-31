import { calibratedFeedMm } from "./e16-raster";
import { writable } from "svelte/store";

type Bridge = { core: { invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> } };
const bridge = (window as Window & { __TAURI__?: Bridge }).__TAURI__;
export const web = !bridge;
export const e16 = web || navigator.userAgent.includes("Linux");
export const needsKey = writable(false);
if (web && /^#key=[a-zA-Z0-9]{16,}$/.test(location.hash)) {
  localStorage.setItem("ety-key", location.hash.slice(5));
  history.replaceState(null, "", location.pathname + location.search);
}

async function api(path: string, job?: number[] | {pages: number[][]; copies: number}) {
  const key = localStorage.getItem("ety-key") ?? "";
  if (!key) {
    needsKey.set(true);
    throw new Error("Otwórz link z kodu QR lub podaj klucz drukarki.");
  }
  const response = await fetch("/api/" + path, {
    method: job ? "POST" : "GET",
    headers: { "X-Etykieciara": key, "Content-Type": "application/json" },
    body: job ? JSON.stringify(job) : undefined,
    cache: "no-store",
    signal: job ? undefined : AbortSignal.timeout(9000),
  });
  needsKey.set(response.status === 403);
  if (!response.ok) throw new Error(await response.text());
  return response.text();
}
export const queueReady = writable(false);
export const proofMode = writable(false);

export type QueueSnapshot = [string, boolean, [number, string, boolean][]];
export async function checkQueue(): Promise<QueueSnapshot> {
  const snapshot: QueueSnapshot = web ? JSON.parse(await api("status")) : await bridge!.core.invoke("e16_status");
  proofMode.set(snapshot[0] === "proof");
  queueReady.set(snapshot[1]);
  return snapshot;
}

export function cancelJobs(ids: number[]) {
  return web ? api("cancel", ids) : bridge!.core.invoke("e16_cancel", { ids });
}

export async function printLabels(pages: number[][], copies: number) {
  const result = web ? await api("print", {pages, copies}) : await bridge!.core.invoke<string>("e16_print", { pages, copies });
  window.dispatchEvent(new Event("ety-printed"));
  return result;
}

export const grossView = writable(localStorage.getItem("e16-view") !== "net");
if (e16) grossView.subscribe((gross) => localStorage.setItem("e16-view", gross ? "gross" : "net"));

function preference(key: string, initial: number) {
  const saved = Number(localStorage.getItem(key) ?? initial);
  const store = writable(Number.isFinite(saved) && saved >= 0 && saved <= 10 ? saved : initial);
  if (e16) store.subscribe((value) => localStorage.setItem(key, String(value)));
  return store;
}

export const startMargin = preference("e16-start-mm", 0);
export const endMargin = preference("e16-end-mm", calibratedFeedMm);
// The previous release persisted its provisional 2.5 mm even on first launch.
if (e16 && localStorage.getItem("e16-feed-calibration") === null) {
  if (localStorage.getItem("e16-extra-feed-mm") === "2.5") localStorage.setItem("e16-extra-feed-mm", "3");
  localStorage.setItem("e16-feed-calibration", "1");
}
export const estimatedFeed = preference("e16-extra-feed-mm", calibratedFeedMm);
export const reverseFeed = writable(e16 && localStorage.getItem("e16-reverse") === "true");
if (e16) reverseFeed.subscribe((value) => localStorage.setItem("e16-reverse", String(value)));
