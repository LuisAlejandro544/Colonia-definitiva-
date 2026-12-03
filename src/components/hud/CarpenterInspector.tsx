// CarpenterInspector.tsx — Inspector cerrable de la Mesa del Carpintero para elegir recetas
// (Tablones, Vasos, Cubos, Puertas, Barriles), añadir encargos manuales o activar producción continua.

import { Minus, Plus, Repeat, X } from 'lucide-react';
import {
  CARPENTER_RECIPES,
  CraftRecipeCode,
  SelectedBenchHud,
  canCraftRecipe,
} from '../../engine/gameState';
import { IconBench } from '../GameIcons';

interface CarpenterInspectorProps {
  bench: SelectedBenchHud;
  storedWood: number;
  storedPlanks: number;
  onSetBenchRecipe: (benchId: number, recipeCode: CraftRecipeCode) => void;
  onQueueBenchOrder: (benchId: number, delta: number) => void;
  onToggleBenchAuto: (benchId: number) => void;
  onCloseInspector: () => void;
}

/** Panel de control de una Mesa del Carpintero seleccionada en el mapa. */
export function CarpenterInspector({
  bench,
  storedWood,
  storedPlanks,
  onSetBenchRecipe,
  onQueueBenchOrder,
  onToggleBenchAuto,
  onCloseInspector,
}: CarpenterInspectorProps) {
  const activeMeta =
    CARPENTER_RECIPES.find((r) => r.code === bench.recipeCode) ?? CARPENTER_RECIPES[0];
  const hasStock = canCraftRecipe(bench.recipeCode, storedWood, storedPlanks);

  return (
    <div
      data-testid="carpenter-inspector"
      className="flex flex-col gap-2 pb-2 border-b border-[#35423d]"
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex items-center gap-2 min-w-0">
          <IconBench />
          <div className="min-w-0">
            <div className="text-xs font-bold text-[#f0eadb] truncate">
              Mesa del Carpintero #{bench.id} · {bench.built ? activeMeta.label : 'Plano en obra'}
            </div>
            <div className="text-[11px] text-[#d4be94] font-mono-num truncate">
              {bench.built
                ? `Avance: ${bench.progressPct}% · Cola: ${bench.queuedOrders} · ${activeMeta.effectTip}`
                : `Requiere 6 de madera en almacén (${bench.progressPct}% montada)`}
            </div>
          </div>
        </div>
        <button
          type="button"
          onClick={onCloseInspector}
          aria-label="Cerrar inspector de carpintería"
          className="engine-btn rounded p-1.5 cursor-pointer min-h-[28px] min-w-[28px] flex items-center justify-center shrink-0"
        >
          <X className="w-4 h-4" />
        </button>
      </div>

      {/* Selector de las 5 recetas artesanales */}
      <div className="flex flex-wrap items-center gap-1">
        {CARPENTER_RECIPES.map((rec) => {
          const selected = bench.recipeCode === rec.code;
          const enough = canCraftRecipe(rec.code, storedWood, storedPlanks);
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
                  ? 'bg-[#c87f32] text-[#121514] border-[#f2ca85]'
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

        <span className={hasStock ? 'text-[#8bc27a]' : 'text-[#e59246]'}>
          {hasStock
            ? `Produce ${activeMeta.outputLabel}`
            : `Falta ${activeMeta.costLabel} en almacén`}
        </span>
      </div>
    </div>
  );
}
