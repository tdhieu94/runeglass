<script setup lang="ts">
// Bản đồ cây passive vẽ bằng canvas: kéo để di chuyển, lăn chuột để phóng to, trỏ vào node để xem.
// Cây ascendancy của nhân vật được dời vào vòng tròn trống giữa cây, như trong game.
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { t } from "./i18n";
import type { TreeMap, TreeMapNode } from "./types";

type Mark = "next" | "add" | "drop";
const props = defineProps<{
  map: TreeMap;
  nodes: number[];
  attributes: Record<string, "str" | "dex" | "int">;
  ascendancy: string | null;
  /** Đánh dấu node theo guide: điểm kế tiếp, còn phải cộng, cần hoàn điểm. */
  marks?: Record<number, Mark>;
  /** Các node cần nhìn thấy ngay khi mở (điểm kế tiếp); đổi thì bản đồ dời theo. */
  focus?: number[];
}>();

const canvas = ref<HTMLCanvasElement | null>(null);
const hover = ref<{ node: TreeMapNode; x: number; y: number; flipX: boolean; flipY: boolean } | null>(null);
const allocated = computed(() => new Set(props.nodes));

/** Bán kính vòng trống giữa cây (điểm xuất phát các class nằm ngay ngoài). */
const HUB = 1300;

interface Drawn { n: TreeMapNode; x: number; y: number; r: number; on: boolean; mark?: Mark }

const wanted = (d: Drawn) => d.mark === "next" || d.mark === "add";

// Một số node có tên và chỉ số riêng theo class; id ascendancy "Monk3" cho biết class.
const swaps = computed(() => {
  const asc = props.ascendancy ?? "";
  const cls = asc.replace(/\d+\w*$/, "");
  return new Map(props.map.swaps.filter((s) => s.of === cls || s.of === asc).map((s) => [s.h, s]));
});
const statsOf = (n: TreeMapNode) => swaps.value.get(n.h)?.stats ?? n.stats;

const scene = computed(() => {
  const asc = props.map.nodes.filter((n) => n.asc && n.asc === props.ascendancy);
  let place = (x: number, y: number) => ({ x, y });
  let k = 1;
  if (asc.length) {
    const xs = asc.map((n) => n.x);
    const ys = asc.map((n) => n.y);
    const cx = (Math.min(...xs) + Math.max(...xs)) / 2;
    const cy = (Math.min(...ys) + Math.max(...ys)) / 2;
    k = (HUB * 0.88) / Math.max(...asc.map((n) => Math.hypot(n.x - cx, n.y - cy)));
    place = (x, y) => ({ x: (x - cx) * k, y: (y - cy) * k });
  }
  const list: Drawn[] = [];
  const byId = new Map<number, Drawn>();
  for (const n of props.map.nodes) {
    if (n.asc && n.asc !== props.ascendancy) continue;
    if (n.kind === "class_start") {
      byId.set(n.h, { n, x: n.x, y: n.y, r: 0, on: allocated.value.has(n.h) });
      continue;
    }
    const at = n.asc ? place(n.x, n.y) : n;
    const r = (n.kind === "keystone" ? 105 : n.kind === "notable" || n.kind === "jewel" ? 75 : 48) * (n.asc ? Math.max(k, 0.7) : 1);
    const d: Drawn = { n, x: at.x, y: at.y, r, on: allocated.value.has(n.h), mark: props.marks?.[n.h] };
    byId.set(n.h, d);
    list.push(d);
  }
  const edges = props.map.edges.flatMap((e) => {
    const a = byId.get(e[0]);
    const b = byId.get(e[1]);
    // Điểm xuất phát class không vẽ, nên bỏ luôn đường nối tới nó.
    if (!a || !b || !a.r || !b.r) return [];
    const c = e.length === 4 ? (a.n.asc ? place(e[2], e[3]) : { x: e[2], y: e[3] }) : null;
    const path = !(a.on && b.on) && (a.on || wanted(a)) && (b.on || wanted(b));
    return [{ a, b, c, kind: a.on && b.on ? "on" : path ? "path" : "off" }];
  });
  return { list, edges };
});

const view = { x: 0, y: 0, k: 0.02 };
let size = { w: 0, h: 0 };
let frame = 0;
let observer: ResizeObserver | undefined;
let touched = false;

const COLORS = { line: "#3f3e39", dot: "#77746b", notable: "#b3b0a7", keystone: "#d9c7a0", jewel: "#7fc7c0", on: "#f0c040", path: "#4f9a62", add: "#74c27a", next: "#8dff9a", drop: "#ff6b5e", str: "#e0705c", dex: "#6cc070", int: "#6f9be8" };

function draw() {
  frame = 0;
  const el = canvas.value;
  const g = el?.getContext("2d");
  if (!el || !g || !size.w) return;
  const dpr = window.devicePixelRatio || 1;
  g.setTransform(dpr, 0, 0, dpr, 0, 0);
  g.clearRect(0, 0, size.w, size.h);
  g.translate(size.w / 2, size.h / 2);
  g.scale(view.k, view.k);
  g.translate(-view.x, -view.y);
  const px = 1 / view.k;
  g.beginPath();
  g.arc(0, 0, HUB, 0, Math.PI * 2);
  g.fillStyle = "rgba(38, 47, 61, 0.45)";
  g.fill();
  for (const kind of ["off", "path", "on"]) {
    g.beginPath();
    for (const e of scene.value.edges) {
      if (e.kind !== kind) continue;
      g.moveTo(e.a.x, e.a.y);
      if (e.c) {
        const from = Math.atan2(e.a.y - e.c.y, e.a.x - e.c.x);
        const to = Math.atan2(e.b.y - e.c.y, e.b.x - e.c.x);
        // Luôn vẽ cung ngắn hơn trong hai cung.
        const turn = (((to - from) % (Math.PI * 2)) + Math.PI * 2) % (Math.PI * 2);
        g.arc(e.c.x, e.c.y, Math.hypot(e.a.x - e.c.x, e.a.y - e.c.y), from, to, turn > Math.PI);
      } else {
        g.lineTo(e.b.x, e.b.y);
      }
    }
    g.strokeStyle = kind === "on" ? COLORS.on : kind === "path" ? COLORS.path : COLORS.line;
    g.lineWidth = kind !== "off" ? Math.max(2.2 * px, 26) : Math.max(0.7 * px, 9);
    g.stroke();
  }
  for (const d of scene.value.list) {
    const attr = props.attributes[d.n.h];
    // Thu nhỏ hết cỡ thì node vẫn phải thấy được.
    const r = Math.max(d.r, (d.on || d.mark ? 2.4 : d.n.kind === "small" || d.n.kind === "attribute" ? 0.9 : 1.5) * px);
    g.beginPath();
    g.arc(d.x, d.y, r, 0, Math.PI * 2);
    g.fillStyle = d.mark ? COLORS[d.mark] : d.on ? (attr ? COLORS[attr] : COLORS.on) : d.n.kind === "keystone" ? COLORS.keystone : d.n.kind === "notable" ? COLORS.notable : d.n.kind === "jewel" ? COLORS.jewel : COLORS.dot;
    g.fill();
    if (d.mark === "next") {
      g.beginPath();
      g.arc(d.x, d.y, r + Math.max(45, 5 * px), 0, Math.PI * 2);
      g.strokeStyle = COLORS.next;
      g.lineWidth = Math.max(16, 2 * px);
      g.stroke();
    }
    if (hover.value?.node.h === d.n.h) {
      g.strokeStyle = "#fff";
      g.lineWidth = 2 * px;
      g.stroke();
    }
  }
}
const redraw = () => {
  frame ||= requestAnimationFrame(draw);
};

function fit(onlyAllocated: boolean) {
  const all = scene.value.list;
  const near = new Set(props.focus);
  const picked = onlyAllocated ? all.filter((d) => d.on) : near.size ? all.filter((d) => near.has(d.n.h)) : all;
  const list = picked.length ? picked : all;
  if (!list.length || !size.w) return;
  const xs = list.map((d) => d.x);
  const ys = list.map((d) => d.y);
  const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  view.x = (x0 + x1) / 2;
  view.y = (y0 + y1) / 2;
  view.k = Math.min(size.w / (x1 - x0 + 900), size.h / (y1 - y0 + 900), 0.2);
  redraw();
}
function show(onlyAllocated: boolean) {
  touched = onlyAllocated;
  hover.value = null;
  fit(onlyAllocated);
}
/** Xem cả cây dù đang có điểm kế tiếp để nhìn vào. */
function showAll() {
  if (!props.focus?.length) return show(false);
  touched = true;
  hover.value = null;
  view.x = view.y = 0;
  const reach = Math.max(...scene.value.list.map((d) => Math.hypot(d.x, d.y)));
  view.k = Math.min(size.w, size.h) / (2 * reach + 900);
  redraw();
}

const at = (e: MouseEvent) => ({ x: (e.offsetX - size.w / 2) / view.k + view.x, y: (e.offsetY - size.h / 2) / view.k + view.y });
function zoomBy(f: number, mx = size.w / 2, my = size.h / 2) {
  const k = Math.min(0.5, Math.max(0.01, view.k * f));
  view.x += (mx - size.w / 2) * (1 / view.k - 1 / k);
  view.y += (my - size.h / 2) * (1 / view.k - 1 / k);
  view.k = k;
  touched = true;
  hover.value = null;
  redraw();
}
// Lăn chuột thường vẫn cuộn trang; giữ Ctrl (hoặc đã bấm vào bản đồ) thì phóng to.
const active = ref(false);
function wheel(e: WheelEvent) {
  if (!active.value && !e.ctrlKey) return;
  e.preventDefault();
  zoomBy(Math.exp(-e.deltaY * 0.0015), e.offsetX, e.offsetY);
}
let drag: { x: number; y: number } | null = null;
function down(e: PointerEvent) {
  active.value = true;
  drag = { x: e.clientX, y: e.clientY };
  canvas.value?.setPointerCapture(e.pointerId);
}
function move(e: PointerEvent) {
  if (drag) {
    view.x -= (e.clientX - drag.x) / view.k;
    view.y -= (e.clientY - drag.y) / view.k;
    drag = { x: e.clientX, y: e.clientY };
    touched = true;
    hover.value = null;
    redraw();
    return;
  }
  const p = at(e);
  let best: Drawn | null = null;
  let min = Infinity;
  for (const d of scene.value.list) {
    const dist = Math.hypot(d.x - p.x, d.y - p.y);
    if (dist < min && dist <= Math.max(d.r, 6 / view.k)) [best, min] = [d, dist];
  }
  if (best?.n.h !== hover.value?.node.h) {
    hover.value = best && { node: best.n, x: e.offsetX, y: e.offsetY, flipX: e.offsetX > size.w * 0.55, flipY: e.offsetY > size.h * 0.6 };
    redraw();
  }
}
const up = () => {
  drag = null;
};
function leave() {
  active.value = false;
  if (hover.value) {
    hover.value = null;
    redraw();
  }
}

onMounted(() => {
  const el = canvas.value!;
  observer = new ResizeObserver(() => {
    // Tab đang ẩn thì kích thước là 0: giữ nguyên, vẽ lại khi hiện ra.
    if (!el.clientWidth) return;
    size = { w: el.clientWidth, h: el.clientHeight };
    const dpr = window.devicePixelRatio || 1;
    el.width = Math.round(size.w * dpr);
    el.height = Math.round(size.h * dpr);
    if (touched) redraw();
    else fit(false);
  });
  observer.observe(el);
});
onUnmounted(() => {
  observer?.disconnect();
  cancelAnimationFrame(frame);
});
watch(scene, () => (touched ? redraw() : fit(false)));
watch(
  () => props.focus?.[0],
  () => props.focus?.length && show(false),
);

const attrName = { str: "Strength", dex: "Dexterity", int: "Intelligence" };
const title = (n: TreeMapNode) => {
  const a = props.attributes[n.h];
  return a ? attrName[a] : (swaps.value.get(n.h)?.name ?? n.name);
};
</script>

<template>
  <div class="tree">
    <canvas
      ref="canvas"
      :aria-label="t.chTree"
      role="img"
      @wheel="wheel"
      @pointerdown="down"
      @pointermove="move"
      @pointerup="up"
      @pointercancel="up"
      @pointerleave="leave"
    />
    <div v-if="hover" class="tip" :style="{ left: `${hover.x}px`, top: `${hover.y}px`, transform: `translate(${hover.flipX ? 'calc(-100% - 14px)' : '14px'}, ${hover.flipY ? 'calc(-100% - 8px)' : '8px'})` }">
      <strong>{{ title(hover.node) }}</strong>
      <template v-if="!attributes[hover.node.h]"><p v-for="(s, i) in statsOf(hover.node)" :key="i">{{ s }}</p></template>
      <p class="state" :class="{ on: allocated.has(hover.node.h) }">{{ allocated.has(hover.node.h) ? t.chTaken : t.chNotTaken }}</p>
      <p v-if="marks?.[hover.node.h]" :class="['state', marks[hover.node.h]]">{{ t.treeMark[marks[hover.node.h]] }}</p>
    </div>
    <p v-if="!active && !marks" class="hint">{{ t.chTreeHint }}</p>
    <div class="tools">
      <button v-if="focus?.length" class="small" @click="show(false)">{{ t.treeNext }}</button>
      <button class="small" @click="showAll">{{ t.chTreeAll }}</button>
      <button class="small" @click="show(true)">{{ t.chTreeMine }}</button>
      <button class="small" :aria-label="t.chZoomOut" :title="t.chZoomOut" @click="zoomBy(0.7)">−</button>
      <button class="small" :aria-label="t.chZoomIn" :title="t.chZoomIn" @click="zoomBy(1.4)">+</button>
    </div>
  </div>
</template>

<style scoped>
.tree { position: relative; height: 100%; min-height: 460px; background: var(--side); overflow: hidden; }
canvas { position: absolute; inset: 0; width: 100%; height: 100%; cursor: grab; touch-action: none; }
canvas:active { cursor: grabbing; }
.tip { position: absolute; z-index: 2; width: max-content; max-width: 280px; padding: 8px 10px; background: var(--panel-2); border: 1px solid var(--line-strong); border-radius: 6px; font-size: 12px; pointer-events: none; }
.tip p { margin: 2px 0 0; color: var(--support); }
.tip p.state { margin-top: 6px; color: var(--quiet); }
.tip p.state.on { color: #f0c040; }
.tip p.state.next, .tip p.state.add { margin-top: 0; color: #74c27a; }
.tip p.state.drop { margin-top: 0; color: #ff6b5e; }
.hint { position: absolute; left: 12px; bottom: 12px; margin: 0; padding: 2px 8px; border-radius: 4px; background: rgba(15, 15, 14, 0.88); font-size: 12px; color: var(--quiet); pointer-events: none; }
.tools { position: absolute; right: 10px; bottom: 10px; display: flex; gap: 6px; }
</style>
