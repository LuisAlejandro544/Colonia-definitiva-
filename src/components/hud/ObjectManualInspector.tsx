// ObjectManualInspector.tsx — Panel cerrable del Manual de Objetos, estructuras, paredes, suelos y flora.
// Muestra nombre, categoría, durabilidad (barra y puntos), estado en almacén, uso práctico y receta u origen.

import { BookOpen, Hammer, ShieldCheck, X } from 'lucide-react';
import type { SelectedObjectManualHud } from '../../engine/gameState';

interface ObjectManualInspectorProps {
  object: SelectedObjectManualHud;
  onCloseInspector: () => void;
}

/** Despliega la ficha técnica (Manual) de cualquier objeto, estructura, muro, suelo o recurso inspeccionado. */
export function ObjectManualInspector({ object, onCloseInspector }: ObjectManualInspectorProps) {
  const safeMax = Math.max(1, object.maxDurability);
  const pct = Math.min(100, Math.max(0, Math.round((object.durability / safeMax) * 100)));
  const isBlueprint = object.durability === 0 && object.category.toLowerCase().includes('plano');
  const barColor =
    pct >= 60 ? '#8bc27a' : pct >= 30 ? '#e5b869' : '#ea7a72';

  return (
    <div
      data-testid="object-manual-inspector"
      className="flex flex-col gap-1.5 pb-2 border-b border-[#35423d]"
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex items-start gap-2 min-w-0">
          <div className="mt-0.5 rounded bg-[#18211e] border border-[#3a4b44] p-1.5 shrink-0">
            <BookOpen className="w-4 h-4 text-[#e5b869]" />
          </div>
          <div className="min-w-0">
            <div className="flex flex-wrap items-center gap-1.5">
              <span
                data-testid="object-manual-name"
                className="text-xs font-bold text-[#f0eadb] truncate"
              >
                {object.name}
              </span>
              <span
                data-testid="object-manual-category"
                className="rounded px-1.5 py-0.5 text-[10px] font-semibold bg-[#1c2623] border border-[#3a4b44] text-[#9ed08d]"
              >
                {object.category}
              </span>
              {object.amount > 1 && (
                <span className="font-mono-num text-[10px] text-[#e5b869]">
                  ×{object.amount}
                </span>
              )}
              {object.inStorage && (
                <span className="font-mono-num text-[10px] text-[#8bc27a]">
                  · En almacén
                </span>
              )}
            </div>

            <div className="mt-1 flex items-center gap-2 text-[11px] font-mono-num">
              <span className="inline-flex items-center gap-1 text-[#cbd4cb] shrink-0">
                <ShieldCheck className="w-3.5 h-3.5 text-[#8bc27a]" />
                Durabilidad:
              </span>
              {isBlueprint ? (
                <span
                  data-testid="object-manual-durability"
                  className="text-[#e5b869]"
                >
                  En obra (0 / {object.maxDurability})
                </span>
              ) : (
                <>
                  <div className="w-24 h-1.5 bg-[#101614] border border-[#2d3834] rounded-full overflow-hidden shrink-0">
                    <div
                      className="h-full transition-all"
                      style={{ width: `${pct}%`, backgroundColor: barColor }}
                    />
                  </div>
                  <span
                    data-testid="object-manual-durability"
                    className="text-[#f0eadb]"
                  >
                    {object.durability}/{object.maxDurability} ({pct}%)
                  </span>
                </>
              )}
            </div>
          </div>
        </div>

        <button
          type="button"
          onClick={onCloseInspector}
          aria-label="Cerrar manual del objeto"
          title="Cerrar manual del objeto"
          className="engine-btn rounded p-1.5 cursor-pointer min-h-[28px] min-w-[28px] flex items-center justify-center shrink-0"
        >
          <X className="w-4 h-4" />
        </button>
      </div>

      <div className="grid grid-cols-1 sm:grid-cols-2 gap-1.5 text-[11px] bg-[#111615] border border-[#2a3531] rounded p-2">
        <div className="text-[#d4dfd3] leading-snug">
          <span className="font-semibold text-[#e5b869]">Uso: </span>
          <span data-testid="object-manual-usage">{object.usage}</span>
        </div>
        <div className="text-[#b8c4b4] leading-snug flex items-start gap-1">
          <Hammer className="w-3.5 h-3.5 text-[#8bc27a] shrink-0 mt-0.5" />
          <div>
            <span className="font-semibold text-[#a8c28c]">Origen / Receta: </span>
            <span data-testid="object-manual-recipe">{object.recipeHint}</span>
          </div>
        </div>
        {object.materialStatus && (
          <div className="sm:col-span-2 text-[#e5b869] font-mono-num pt-0.5 border-t border-[#242e2a]">
            <span className="font-semibold">Materiales en obra: </span>
            <span data-testid="object-manual-materials">{object.materialStatus}</span>
          </div>
        )}
      </div>
    </div>
  );
}
