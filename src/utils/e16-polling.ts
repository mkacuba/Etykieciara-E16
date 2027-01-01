export function pollDelayMs(status: string, activeJob: boolean): number {
  if (status === "offline") return 60_000;
  if (status === "busy" || (status === "ready" && activeJob)) return 2_000;
  return 30_000;
}
