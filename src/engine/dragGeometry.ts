// dragGeometry.ts — Lógica pura para el arrastre táctico estilo RimWorld y mapeo de pinceles.
// Calcula categorías del HUD, códigos numéricos compartidos con Rust WASM, líneas ortogonales y cajas rectangulares.

import {
  BRUSH_CATEGORIES,
  BrushCategoryId,
  DragSelectionSummary,
  DragShapeKind,
  MASON_BENCH_STONE_COST,
  PLANK_FLOOR_COST,
  WOOD_BENCH_COST,
  WOOD_DOOR_PLANK_COST,
  WOOD_WALL_COST,
  ZoneBrushMode,
} from './colonyConstants';

/** Devuelve la pestaña de categoría correspondiente a un pincel del HUD. */
export function getCategoryForBrush(brush: ZoneBrushMode): BrushCategoryId {
  for (const cat of BRUSH_CATEGORIES) {
    if (cat.brushes.includes(brush)) return cat.id;
  }
  return 'construir';
}

/** Convierte un pincel del HUD al código numérico compartido con el motor Rust WASM. */
export function getBrushToolCode(brush: ZoneBrushMode): number {
  switch (brush) {
    case 'add_zone':
      return 1;
    case 'remove_zone':
      return 2;
    case 'designate_chop':
      return 3;
    case 'designate_mine':
      return 4;
    case 'designate_cut':
      return 5;
    case 'build_wall':
      return 6;
    case 'build_door':
      return 7;
    case 'build_floor':
      return 8;
    case 'build_bench':
      return 9;
    case 'build_mason_bench':
      return 10;
    case 'build_furnace':
      return 11;
    case 'build_statue':
      return 12;
    case 'plant_tree':
      return 13;
    case 'add_farm':
      return 14;
    default:
      return 0;
  }
}

/** Indica la geometría de arrastre estilo RimWorld para cada pincel (línea ortogonal, caja rectangular o loseta única). */
export function getBrushDragShape(brush: ZoneBrushMode): DragShapeKind {
  switch (brush) {
    case 'inspect':
      return 'none';
    case 'build_wall':
    case 'build_door':
      return 'line';
    case 'build_bench':
    case 'build_mason_bench':
    case 'build_furnace':
    case 'build_statue':
      return 'single';
    default:
      return 'rect';
  }
}

/** Calcula losetas en línea ortogonal (horizontal o vertical dominante) idéntica a `World::orthogonal_line_tiles`. */
export function computeOrthogonalLineTiles(
  x0: number,
  y0: number,
  x1: number,
  y1: number,
  gridW = 128,
  gridH = 128
): Array<[number, number]> {
  const maxX = Math.max(0, gridW - 1);
  const maxY = Math.max(0, gridH - 1);
  const sx = Math.min(maxX, Math.max(0, Math.trunc(x0)));
  const sy = Math.min(maxY, Math.max(0, Math.trunc(y0)));
  const ex = Math.min(maxX, Math.max(0, Math.trunc(x1)));
  const ey = Math.min(maxY, Math.max(0, Math.trunc(y1)));
  const dx = Math.abs(sx - ex);
  const dy = Math.abs(sy - ey);
  const out: Array<[number, number]> = [];
  if (dx >= dy) {
    const a = Math.min(sx, ex);
    const b = Math.max(sx, ex);
    for (let x = a; x <= b; x += 1) {
      out.push([x, sy]);
    }
  } else {
    const a = Math.min(sy, ey);
    const b = Math.max(sy, ey);
    for (let y = a; y <= b; y += 1) {
      out.push([sx, y]);
    }
  }
  return out;
}

/** Calcula losetas de una caja rectangular estilo RimWorld entre inicio y fin del arrastre. */
export function computeRectTiles(
  x0: number,
  y0: number,
  x1: number,
  y1: number,
  gridW = 128,
  gridH = 128
): Array<[number, number]> {
  const maxX = Math.max(0, gridW - 1);
  const maxY = Math.max(0, gridH - 1);
  const sx = Math.min(maxX, Math.max(0, Math.trunc(x0)));
  const sy = Math.min(maxY, Math.max(0, Math.trunc(y0)));
  const ex = Math.min(maxX, Math.max(0, Math.trunc(x1)));
  const ey = Math.min(maxY, Math.max(0, Math.trunc(y1)));
  const minX = Math.min(sx, ex);
  const maxTX = Math.max(sx, ex);
  const minY = Math.min(sy, ey);
  const maxTY = Math.max(sy, ey);
  const out: Array<[number, number]> = [];
  for (let y = minY; y <= maxTY; y += 1) {
    for (let x = minX; x <= maxTX; x += 1) {
      out.push([x, y]);
    }
  }
  return out;
}

/** Resume la selección viva del arrastre RimWorld (cantidad de losetas, dimensiones y costo estimado). */
export function getDragSelectionSummary(
  brush: ZoneBrushMode,
  x0: number,
  y0: number,
  x1: number,
  y1: number,
  gridW = 128,
  gridH = 128
): DragSelectionSummary {
  const shape = getBrushDragShape(brush);
  let width = 1;
  let height = 1;
  let tileCount = 0;

  if (shape === 'line') {
    const tiles = computeOrthogonalLineTiles(x0, y0, x1, y1, gridW, gridH);
    tileCount = tiles.length;
    if (tiles.length > 0) {
      const xs = tiles.map((t) => t[0]);
      const ys = tiles.map((t) => t[1]);
      width = Math.max(...xs) - Math.min(...xs) + 1;
      height = Math.max(...ys) - Math.min(...ys) + 1;
    }
  } else if (shape === 'rect') {
    const minX = Math.min(Math.max(0, Math.trunc(x0)), Math.max(0, gridW - 1));
    const maxX = Math.min(Math.max(0, Math.trunc(x1)), Math.max(0, gridW - 1));
    const minY = Math.min(Math.max(0, Math.trunc(y0)), Math.max(0, gridH - 1));
    const maxY = Math.min(Math.max(0, Math.trunc(y1)), Math.max(0, gridH - 1));
    width = Math.abs(maxX - minX) + 1;
    height = Math.abs(maxY - minY) + 1;
    tileCount = width * height;
  } else if (shape === 'single') {
    tileCount = 1;
  }

  const labels: Record<ZoneBrushMode, string> = {
    inspect: 'Inspeccionar',
    add_zone: '+ Almacén',
    remove_zone: 'Borrar zona',
    designate_chop: 'Talar árboles',
    designate_mine: 'Minar vetas',
    designate_cut: 'Cortar arbustos',
    build_wall: 'Pared',
    build_door: 'Puerta',
    build_floor: 'Suelo',
    build_bench: 'Mesa Carpintero',
    build_mason_bench: 'Mesa Cantero',
    build_furnace: 'Horno de piedra',
    build_statue: 'Estatua tallada',
    plant_tree: 'Zona de brotes',
    add_farm: 'Cultivo',
  };

  let costSummary: string | null = null;
  if (brush === 'build_wall') costSummary = `${tileCount * WOOD_WALL_COST} Madera`;
  else if (brush === 'build_door') costSummary = `${tileCount} Pt / ${tileCount * WOOD_DOOR_PLANK_COST} Tabl.`;
  else if (brush === 'build_floor') costSummary = `${tileCount * PLANK_FLOOR_COST} Tablones`;
  else if (brush === 'build_bench') costSummary = `${WOOD_BENCH_COST} Madera`;
  else if (brush === 'build_mason_bench') costSummary = `${MASON_BENCH_STONE_COST} Piedra`;
  else if (brush === 'build_furnace') costSummary = '1 Horno portátil';
  else if (brush === 'build_statue') costSummary = '1 Estatua portátil';

  return {
    tileCount,
    width,
    height,
    shape,
    label: labels[brush],
    costSummary,
  };
}
