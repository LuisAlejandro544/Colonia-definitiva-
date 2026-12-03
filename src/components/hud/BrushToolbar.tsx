// BrushToolbar.tsx — Barra inferior de pinceles de construcción, zonas, cultivo y designaciones autónomas.

import {
  Axe,
  BrickWall,
  Eraser,
  Layers,
  Pickaxe,
  Scissors,
  Shuffle,
  Sprout,
} from 'lucide-react';
import {
  CROP_OPTIONS,
  CropKindCode,
  PLANK_FLOOR_COST,
  WOOD_BENCH_COST,
  WOOD_DOOR_PLANK_COST,
  WOOD_WALL_COST,
  ZoneBrushMode,
} from '../../engine/gameState';
import { IconBench, IconDoor, IconFloor } from '../GameIcons';

interface BrushToolbarProps {
  zoneBrush: ZoneBrushMode;
  selectedCrop: CropKindCode;
  potatoSeeds: number;
  carrotSeeds: number;
  onChangeZoneBrush: (mode: ZoneBrushMode) => void;
  onChangeSelectedCrop: (crop: CropKindCode) => void;
  onRandomStorageZone: () => void;
}

/** Renderiza el selector de semilla (cuando aplica) y todos los pinceles de órdenes sobre el mapa. */
export function BrushToolbar({
  zoneBrush,
  selectedCrop,
  potatoSeeds,
  carrotSeeds,
  onChangeZoneBrush,
  onChangeSelectedCrop,
  onRandomStorageZone,
}: BrushToolbarProps) {
  const activeSeeds = selectedCrop === 0 ? potatoSeeds : carrotSeeds;

  return (
    <>
      {zoneBrush === 'add_farm' && (
        <div
          data-testid="farm-crop-picker"
          className="flex flex-wrap items-center gap-1.5 pb-1.5 border-b border-[#35423d] text-[11px]"
        >
          <span className="text-[#a8c28c] font-semibold">Semilla a plantar:</span>
          {CROP_OPTIONS.map((crop) => {
            const active = selectedCrop === crop.code;
            const seeds = crop.code === 0 ? potatoSeeds : carrotSeeds;
            return (
              <button
                key={crop.code}
                type="button"
                data-testid={crop.code === 0 ? 'crop-select-potato' : 'crop-select-carrot'}
                onClick={() => onChangeSelectedCrop(crop.code)}
                aria-pressed={active}
                className={`rounded px-2.5 py-1 text-xs font-semibold border transition cursor-pointer ${
                  active
                    ? crop.code === 0
                      ? 'bg-[#5a843d] text-[#f4f1e6] border-[#9fd474]'
                      : 'bg-[#b46428] text-[#fff6ea] border-[#f0a558]'
                    : 'engine-btn'
                }`}
              >
                {crop.label} ({seeds})
              </button>
            );
          })}
          {activeSeeds <= 0 && (
            <span className="text-[#f0c351] font-mono-num">
              Sin semillas: corta arbustos o cosecha para obtener más
            </span>
          )}
        </div>
      )}

      <div className="flex flex-wrap items-center gap-1 sm:gap-1.5">
        <button
          type="button"
          onClick={() => onChangeZoneBrush(zoneBrush === 'add_zone' ? 'inspect' : 'add_zone')}
          aria-pressed={zoneBrush === 'add_zone'}
          className={`rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] whitespace-nowrap border transition ${
            zoneBrush === 'add_zone'
              ? 'bg-[#c87f32] text-[#121514] border-[#e5b869]'
              : 'engine-btn'
          }`}
        >
          <Layers className="w-3.5 h-3.5" />
          <span>+ Almacén</span>
        </button>

        <button
          type="button"
          onClick={() => onChangeZoneBrush(zoneBrush === 'build_wall' ? 'inspect' : 'build_wall')}
          aria-pressed={zoneBrush === 'build_wall'}
          title={`Construir pared de madera (${WOOD_WALL_COST} de madera por loseta)`}
          className={`rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] whitespace-nowrap border transition ${
            zoneBrush === 'build_wall'
              ? 'bg-[#9b6536] text-[#faf3e6] border-[#dfb07c]'
              : 'engine-btn'
          }`}
        >
          <BrickWall className="w-3.5 h-3.5" />
          <span>Pared ({WOOD_WALL_COST}M)</span>
        </button>

        <button
          type="button"
          data-testid="brush-build-door"
          onClick={() => onChangeZoneBrush(zoneBrush === 'build_door' ? 'inspect' : 'build_door')}
          aria-pressed={zoneBrush === 'build_door'}
          title={`Construir puerta de madera transitable (1 puerta fabricada o ${WOOD_DOOR_PLANK_COST} tablones)`}
          className={`rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] whitespace-nowrap border transition ${
            zoneBrush === 'build_door'
              ? 'bg-[#9b6536] text-[#faf3e6] border-[#e5b869]'
              : 'engine-btn'
          }`}
        >
          <IconDoor />
          <span>Puerta ({WOOD_DOOR_PLANK_COST}T)</span>
        </button>

        <button
          type="button"
          data-testid="brush-build-floor"
          onClick={() => onChangeZoneBrush(zoneBrush === 'build_floor' ? 'inspect' : 'build_floor')}
          aria-pressed={zoneBrush === 'build_floor'}
          title={`Colocar suelo de tablones de madera (${PLANK_FLOOR_COST} tablones · +25% velocidad de paso)`}
          className={`rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] whitespace-nowrap border transition ${
            zoneBrush === 'build_floor'
              ? 'bg-[#a6723a] text-[#fff6e8] border-[#ecc58c]'
              : 'engine-btn'
          }`}
        >
          <IconFloor />
          <span>Suelo ({PLANK_FLOOR_COST}T)</span>
        </button>

        <button
          type="button"
          data-testid="brush-build-bench"
          onClick={() => onChangeZoneBrush(zoneBrush === 'build_bench' ? 'inspect' : 'build_bench')}
          aria-pressed={zoneBrush === 'build_bench'}
          title={`Colocar Mesa del Carpintero (${WOOD_BENCH_COST} de madera) para fabricar tablones, vasos, cubos, puertas y barriles`}
          className={`rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] whitespace-nowrap border transition ${
            zoneBrush === 'build_bench'
              ? 'bg-[#c87f32] text-[#121514] border-[#f2ca85]'
              : 'engine-btn'
          }`}
        >
          <IconBench />
          <span>Mesa ({WOOD_BENCH_COST}M)</span>
        </button>

        <button
          type="button"
          onClick={() => onChangeZoneBrush(zoneBrush === 'add_farm' ? 'inspect' : 'add_farm')}
          aria-pressed={zoneBrush === 'add_farm'}
          title="Crear zona de cultivo y elegir qué sembrar (Papas o Zanahorias)"
          className={`rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] whitespace-nowrap border transition ${
            zoneBrush === 'add_farm'
              ? 'bg-[#5a843d] text-[#f4f1e6] border-[#9fd474]'
              : 'engine-btn'
          }`}
        >
          <Sprout className="w-3.5 h-3.5" />
          <span>Cultivo</span>
        </button>

        <button
          type="button"
          onClick={() =>
            onChangeZoneBrush(zoneBrush === 'designate_chop' ? 'inspect' : 'designate_chop')
          }
          aria-pressed={zoneBrush === 'designate_chop'}
          title="Designar árboles en el mapa para talar"
          className={`rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] whitespace-nowrap border transition ${
            zoneBrush === 'designate_chop'
              ? 'bg-[#d48b38] text-[#121514] border-[#f0c078]'
              : 'engine-btn'
          }`}
        >
          <Axe className="w-3.5 h-3.5" />
          <span>Talar</span>
        </button>

        <button
          type="button"
          onClick={() =>
            onChangeZoneBrush(zoneBrush === 'designate_mine' ? 'inspect' : 'designate_mine')
          }
          aria-pressed={zoneBrush === 'designate_mine'}
          title="Designar menas de roca en el mapa para minar"
          className={`rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] whitespace-nowrap border transition ${
            zoneBrush === 'designate_mine'
              ? 'bg-[#4c9cb8] text-[#0e1518] border-[#8cd6ee]'
              : 'engine-btn'
          }`}
        >
          <Pickaxe className="w-3.5 h-3.5" />
          <span>Minar</span>
        </button>

        <button
          type="button"
          onClick={() =>
            onChangeZoneBrush(zoneBrush === 'designate_cut' ? 'inspect' : 'designate_cut')
          }
          aria-pressed={zoneBrush === 'designate_cut'}
          title="Designar arbustos en el mapa para cortar y obtener Palos"
          className={`rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] whitespace-nowrap border transition ${
            zoneBrush === 'designate_cut'
              ? 'bg-[#4e7a48] text-[#f3f5ea] border-[#96cf86]'
              : 'engine-btn'
          }`}
        >
          <Scissors className="w-3.5 h-3.5" />
          <span>Cortar</span>
        </button>

        <button
          type="button"
          onClick={() => onChangeZoneBrush(zoneBrush === 'remove_zone' ? 'inspect' : 'remove_zone')}
          aria-pressed={zoneBrush === 'remove_zone'}
          title="Borrar zonas de almacén, cultivo, paredes o desmarcar órdenes"
          className={`rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] whitespace-nowrap border transition ${
            zoneBrush === 'remove_zone'
              ? 'bg-[#9b3d3d] text-[#f5ecea] border-[#ea7a72]'
              : 'engine-btn'
          }`}
        >
          <Eraser className="w-3.5 h-3.5" />
          <span>- Zona</span>
        </button>

        <button
          type="button"
          onClick={onRandomStorageZone}
          title="Crear zona de almacenamiento aleatoria en el mapa"
          className="engine-btn rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] whitespace-nowrap"
        >
          <Shuffle className="w-3.5 h-3.5 text-[#e5b869]" />
          <span className="hidden sm:inline">Zona aleatoria</span>
        </button>
      </div>
    </>
  );
}
