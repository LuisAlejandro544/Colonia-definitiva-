// FarmInspector.tsx — Inspector cerrable de zona de cultivo para alternar entre Papas y Zanahorias.

import { Sprout, X } from 'lucide-react';
import { CROP_OPTIONS, CropKindCode, SelectedFarmHud } from '../../engine/gameState';

interface FarmInspectorProps {
  farm: SelectedFarmHud;
  potatoSeeds: number;
  carrotSeeds: number;
  onSelectFarmCrop: (tileIdx: number, crop: CropKindCode) => void;
  onCloseInspector: () => void;
}

/** Muestra el progreso de una parcela y permite cambiar toda la zona conectada entre Papas y Zanahorias. */
export function FarmInspector({
  farm,
  potatoSeeds,
  carrotSeeds,
  onSelectFarmCrop,
  onCloseInspector,
}: FarmInspectorProps) {
  return (
    <div
      data-testid="farm-inspector"
      className="flex flex-col gap-1.5 pb-2 border-b border-[#35423d]"
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex items-center gap-2 min-w-0">
          <Sprout className="w-4 h-4 text-[#8bc27a] shrink-0" />
          <div className="min-w-0">
            <div className="text-xs font-bold text-[#f0eadb] truncate">
              Zona de Cultivo · {farm.cropName}
            </div>
            <div className="text-[11px] text-[#a8c28c] font-mono-num truncate">
              {farm.stageName} ({farm.growthPct}%) · {farm.zoneCells} parcela(s)
            </div>
          </div>
        </div>
        <button
          type="button"
          onClick={onCloseInspector}
          aria-label="Cerrar inspector de cultivo"
          className="engine-btn rounded p-1.5 cursor-pointer min-h-[28px] min-w-[28px] flex items-center justify-center shrink-0"
        >
          <X className="w-4 h-4" />
        </button>
      </div>
      <div className="flex flex-wrap items-center gap-1.5 text-[11px]">
        <span className="text-[#98a898]">Cultivar en esta zona:</span>
        {CROP_OPTIONS.map((crop) => {
          const isActive = farm.cropCode === crop.code;
          const seeds = crop.code === 0 ? potatoSeeds : carrotSeeds;
          return (
            <button
              key={crop.code}
              type="button"
              onClick={() => onSelectFarmCrop(farm.tileIdx, crop.code)}
              aria-pressed={isActive}
              className={`rounded px-2 py-1 text-xs font-semibold border transition cursor-pointer ${
                isActive
                  ? 'bg-[#2a382e] border-[#8bc27a] text-[#f0eadb]'
                  : 'engine-btn'
              }`}
            >
              {crop.label} ({seeds})
            </button>
          );
        })}
      </div>
    </div>
  );
}
