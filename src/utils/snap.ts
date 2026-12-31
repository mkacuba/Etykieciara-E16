type Box = { left: number; top: number; width: number; height: number };

function axis(origin: number, size: number, targets: number[], radius: number) {
  let best: { delta: number; guide: number } | undefined;
  for (const anchor of [origin, origin + size / 2, origin + size]) {
    for (const guide of targets) {
      const delta = guide - anchor;
      if (Math.abs(delta) <= radius && (!best || Math.abs(delta) < Math.abs(best.delta))) best = { delta, guide };
    }
  }
  return best;
}

/** All coordinates are in label dots. The tolerance stays constant on screen. */
export function snap(box: Box, others: Box[], width: number, height: number, zoom: number) {
  const xs = [0, width / 2, width];
  const ys = [0, height / 2, height];
  for (const b of others) {
    xs.push(b.left, b.left + b.width / 2, b.left + b.width);
    ys.push(b.top, b.top + b.height / 2, b.top + b.height);
  }
  const radius = Math.min(8, 5 / zoom);
  return { x: axis(box.left, box.width, xs, radius), y: axis(box.top, box.height, ys, radius) };
}
