// CarpenterInspector.tsx — Inspector cerrable para Mesa del Carpintero (Tablones, Vasos, Cubos, Puertas, Barriles)
// y Mesa de Cantero (Ladrillos de piedra, Hornos de piedra, Estatuas talladas), con rotación e insumos físicos.

import { Minus, Plus, Repeat, RotateCw, X } from 'lucide-react';
import {
  CARPENTER_RECIPES,
  CraftRecipeCode,
  MASON_RECIPES,
  SelectedBenchHud,
  canCraftRecipe,
} from '../../engine/gameState';
import { IconBench, IconMasonBench } from '../GameIcons';

interface CarpenterInspectorProps {
  bench: SelectedBenchHud;
  storedWood: number;
  storedPlanks: number;
  storedStone: number;
  storedBricks: number;
  storedCoal: number;
  onSetBenchRecipe: (benchId: number, recipeCode: CraftRecipeCode) => void;
  onQueueBenchOrder: (benchId: number, delta: number) => void;
  onToggleBenchAuto: (benchId: number) => void;
  onRotateBench: (benchId: number) => void;
  onCloseInspector: () => void;
}

/** Panel de control de una Mesa del Carpintero o Mesa de Cantero seleccionada en el mapa. */
export function CarpenterInspector({
  bench,
  storedWood,
  storedPlanks,
  storedStone,
  storedBricks,
  storedCoal,
  onSetBenchRecipe,
  onQueueBenchOrder,
  onToggleBenchAuto,
  onRotateBench,
  onCloseInspector,
}: CarpenterInspectorProps) {
  const isMason = bench.kind === 1;
  const recipes = isMason ? MASON_RECIPES : CARPENTER_RECIPES;
  const activeMeta = recipes.find((r) => r.code === bench.recipeCode) ?? recipes[0];
  const hasStock = canCraftRecipe(
    activeMeta.code,
    storedWood,
    storedPlanks,
    storedStone,
    storedBricks,
    storedCoal
  );
  const buildReady = bench.buildDelivered >= bench.buildRequired;
  const craftReady = bench.craftInputStock >= bench.craftInputRequired;

  return (
    <div
      data-testid="carpenter-inspector"
      className="flex flex-col gap-2 pb-2 border-b border-[#35423d]"
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex items-center gap-2 min-w-0">
          {isMason ? <IconMasonBench /> : <IconBench />}
          <div className="min-w-0">
            <div className="text-xs font-bold text-[#f0eadb] truncate">
              {isMason ? `Mesa de Cantero #${bench.id}` : `Mesa del Carpintero #${bench.id}`} ·{' '}
              {bench.built ? activeMeta.label : 'Plano en obra'} · Orientación: {bench.rotationLabel}
            </div>
            <div className="text-[11px] text-[#d4be94] font-mono-num truncate">
              {bench.built
                ? `Insumos en mesa: ${bench.craftInputStock}/${bench.craftInputRequired} (${bench.craftInputLabel}) · Avance: ${bench.progressPct}% · Cola: ${bench.queuedOrders} · Durabilidad ${bench.durability}/${bench.maxDurability}`
                : `Materiales en obra: ${bench.buildDelivered}/${bench.buildRequired} (${isMason ? 'Piedra' : 'Madera'}) · ${bench.progressPct}% montada · Máx. ${bench.maxDurability}`}
            </div>
          </div>
        </div>
        <div className="flex items-center gap-1 shrink-0">
          <button
            type="button"
            data-testid="btn-rotate-bench"
            onClick={() => onRotateBench(bench.id)}
            aria-label="Rotar mesa 90 grados"
            title="Rotar mesa 90° (tecla R)"
            className="engine-btn rounded px-2 py-1 cursor-pointer min-h-[28px] flex items-center gap-1 text-[11px] font-semibold"
          >
            <RotateCw className="w-3.5 h-3.5 text-[#e5b869]" />
            <span className="hidden sm:inline">Rotar (R)</span>
          </button>
          <button
            type="button"
            onClick={onCloseInspector}
            aria-label="Cerrar inspector de taller"
            className="engine-btn rounded p-1.5 cursor-pointer min-h-[28px] min-w-[28px] flex items-center justify-center shrink-0"
          >
            <X className="w-4 h-4" />
          </button>
        </div>
      </div>

      {/* Selector de recetas del taller activo */}
      <div className="flex flex-wrap items-center gap-1">
        {recipes.map((rec) => {
          const selected = bench.recipeCode === rec.code;
          const enough = canCraftRecipe(
            rec.code,
            storedWood,
            storedPlanks,
            storedStone,
            storedBricks,
            storedCoal
          );
          return (
            <button
              key={rec.code}
              type="button"
              data-testid={`bench-recipe-${rec.code}`}
              onClick={() => onSetBenchRecipe(bench.id, rec.code)}
              aria-pressed={selected}
              title={`${rec.costLabel} -> ${rec.outputLabel} · ${rec.effectTip}`}
              className={`rounded px-2 py-1 text-[11px] font-semibold border transition cursor-pointer ${
                selected
                  ? isMason
                    ? 'bg-[#6e7b84] text-[#f5f8fa] border-[#cad4da]'
                    : 'bg-[#c87f32] text-[#121514] border-[#f2ca85]'
                  : enough
                    ? 'engine-btn text-[#ece5d3]'
                    : 'engine-btn text-[#8a968b] opacity-80'
              }`}
            >
              {rec.shortLabel} ({rec.costLabel})
            </button>
          );
        })}
      </div>

      {/* Controles de cola manual y fabricación automática */}
      <div className="flex flex-wrap items-center justify-between gap-2 text-[11px] font-mono-num">
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            data-testid="bench-queue-dec"
            onClick={() => onQueueBenchOrder(bench.id, -1)}
            aria-label="Restar encargo"
            className="engine-btn rounded p-1 cursor-pointer min-h-[28px] min-w-[28px] flex items-center justify-center"
          >
            <Minus className="w-3.5 h-3.5" />
          </button>
          <span className="text-[#f0eadb] px-1">Encargos: {bench.queuedOrders}</span>
          <button
            type="button"
            data-testid="bench-queue-inc"
            onClick={() => onQueueBenchOrder(bench.id, 1)}
            aria-label="Sumar encargo"
            className="engine-btn rounded px-2 py-1 cursor-pointer min-h-[28px] flex items-center gap-1 font-semibold"
          >
            <Plus className="w-3.5 h-3.5" />
            <span>+1</span>
          </button>
          <button
            type="button"
            data-testid="bench-auto-toggle"
            onClick={() => onToggleBenchAuto(bench.id)}
            aria-pressed={bench.autoCraft}
            className={`rounded px-2 py-1 border cursor-pointer min-h-[28px] flex items-center gap-1 font-semibold transition ${
              bench.autoCraft
                ? 'bg-[#2a382e] border-[#8bc27a] text-[#e8f0e4]'
                : 'engine-btn text-[#b8c4b4]'
            }`}
          >
            <Repeat className="w-3 h-3" />
            <span>Auto: {bench.autoCraft ? 'Sí' : 'No'}</span>
          </button>
        </div>

        <span className={bench.built ? (craftReady || hasStock ? 'text-[#8bc27a]' : 'text-[#e59246]') : (buildReady ? 'text-[#8bc27a]' : 'text-[#e5b869]')}>
          {!bench.built
            ? buildReady
              ? 'Materiales listos · Constructor montando'
              : 'Transportistas llevan materiales a obra'
            : craftReady
              ? `Insumos en mesa · Produce ${activeMeta.outputLabel}`
              : hasStock
                ? `En almacén · Llevarán insumos a la mesa`
                : `Falta ${activeMeta.costLabel} en almacén`}
        </span>
      </div>
    </div>
  );
}
