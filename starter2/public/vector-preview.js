// Draw the player's construction in Cartesian coordinates. The flag is the given goal.
export function drawVectorPreview(plot, caption, a, b, c1, c2, dependent) {
  const target = { x: 4, y: 2 };
  const origin = { x: 0, y: 0 };
  const joint = a && b && Number.isFinite(c1) ? { x: c1 * a.x, y: c1 * a.y } : null;
  const end = joint && Number.isFinite(c2) ? { x: joint.x + c2 * b.x, y: joint.y + c2 * b.y } : null;
  const points = [target, joint, end].filter(Boolean);
  const overflow = points.some(p => !Number.isFinite(p.x) || !Number.isFinite(p.y));
  const visible = overflow ? [target] : points;
  const scale = Math.min(21, ...visible.flatMap(p => [148 / Math.abs(p.x), 75 / Math.abs(p.y)]));
  const project = p => [170 + p.x * scale, 98 - p.y * scale];
  const layer = document.createDocumentFragment();
  function shape(tag, attributes) {
    const node = document.createElementNS('http://www.w3.org/2000/svg', tag);
    for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
    layer.append(node);
    return node;
  }
  function line(x1, y1, x2, y2, stroke, width, extra = {}) {
    shape('line', { x1, y1, x2, y2, stroke, 'stroke-width': width, ...extra });
  }
  function arrow(from, to, color, width) {
    const [x, y] = project(from);
    const [u, v] = project(to);
    const length = Math.hypot(u - x, v - y);
    if (length < 1) return;
    line(x, y, u, v, color, width);
    const head = Math.min(9, length * 0.5);
    const dx = (u - x) / length * head;
    const dy = (v - y) / length * head;
    shape('polygon', { points: `${u},${v} ${u-dx-dy/2},${v-dy+dx/2} ${u-dx+dy/2},${v-dy-dx/2}`, fill: color });
  }
  line(0, 98, 340, 98, '#626982', 1);
  line(170, 0, 170, 196, '#626982', 1);
  if (dependent && a) {
    const extent = 400 / Math.hypot(a.x, a.y);
    line(170 - a.x * extent, 98 + a.y * extent, 170 + a.x * extent, 98 - a.y * extent,
      '#b6a4da', 2, { 'stroke-dasharray': '5 4' });
  }
  if (!overflow && joint) arrow(origin, joint, '#7dcfff', 5);
  if (!overflow && end) arrow(joint, end, '#9ece6a', 3);
  shape('circle', { cx: 170, cy: 98, r: 2, fill: '#ddd' });
  if (!overflow && end) {
    const [cx, cy] = project(end);
    shape('circle', { cx, cy, r: 4, fill: 'none', stroke: '#9ece6a', 'stroke-width': 2 });
  }
  const [x, y] = project(target);
  line(x, y, x, y - 15, '#ffcf70', 2);
  shape('path', { d: `M${x} ${y-16} l13 4 -13 4 z`, fill: '#ffcf70' });
  plot.replaceChildren(layer);
  const format = n => String(Number(n.toPrecision(8)));
  let text = 'Pilih kedua kolom dan masukkan koefisien untuk menggambar lintasan.';
  if (overflow) text = 'Nilai terlalu besar untuk digambar.';
  else if (end) text = `Titik akhir ≈ (${format(end.x)}, ${format(end.y)}).`;
  else if (joint) text = `Ujung pertama ≈ (${format(joint.x)}, ${format(joint.y)}). Masukkan c₂ untuk melanjutkan.`;
  if (dependent) text += ` Semua kombinasi ${a.label} dan ${b.label} berada pada garis putus-putus.`;
  caption.textContent = text;
}
