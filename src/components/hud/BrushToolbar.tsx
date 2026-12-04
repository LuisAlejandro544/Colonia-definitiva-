// BrushToolbar.tsx — Barra inferior compacta con 3 pestañas de categoría (Construir, Zonas y Flora, Órdenes),
// botón explícito de Inspeccionar y una única fila horizontal apta para móvil apaisado y escritorio.

import { useEffect, useState } from 'react';
import {
  Axe,
  BrickWall,
  Eraser,
  Layers,
  MousePointerClick,
  Pickaxe,
  RotateCw,
  Scissors,
  Shuffle,
  Sprout,
} from 'lucide-react';
import {
  BRUSH_CATEGORIES,
  BrushCategoryId,
  CROP_OPTIONS,
  CropKindCode,
  MASON_BENCH_STONE_COST,
  PLANK_FLOOR_COST,
  WOOD_BENCH_COST,
  WOOD_DOOR_PLANK_COST,
  WOOD_WALL_COST,
  ZoneBrushMode,
  formatBenchRotationLabel,
  getBrushDragShape,
  getCategoryForBrush,
} from '../../engine/gameState';
import {
  IconBench,
  IconDoor,
  IconFloor,
  IconFurnace,
  IconMasonBench,
  IconSapling,
  IconStatue,
} from '../GameIcons';

interface BrushToolbarProps {
  zoneBrush: ZoneBrushMode;
  selectedCrop: CropKindCode;
  benchRotation: number;
  potatoSeeds: number;
  carrotSeeds: number;
  treeSaplings: number;
  onChangeZoneBrush: (mode: ZoneBrushMode) => void;
  onChangeSelectedCrop: (crop: CropKindCode) => void;
  onRotatePreview: () => void;
  onRandomStorageZone: () => void;
}

/** Barra modular de pinceles agrupada en 3 pestañas de 1 sola fila para evitar saturación en móvil horizontal. */
export function BrushToolbar({
  zoneBrush,
  selectedCrop,
  benchRotation,
  potatoSeeds,
  carrotSeeds,
  treeSaplings,
  onChangeZoneBrush,
  onChangeSelectedCrop,
  onRotatePreview,
  onRandomStorageZone,
}: BrushToolbarProps) {
  const [activeTab, setActiveTab] = useState<BrushCategoryId>('construir');
  const activeSeeds = selectedCrop === 0 ? potatoSeeds : carrotSeeds;

  useEffect(() => {
    if (zoneBrush !== 'inspect') {
      setActiveTab(getCategoryForBrush(zoneBrush));
    }
  }, [zoneBrush]);

  const toggleBrush = (mode: ZoneBrushMode) => {
    onChangeZoneBrush(zoneBrush === mode ? 'inspect' : mode);
  };

  const dragShape = getBrushDragShape(zoneBrush);
  const dragHint =
    zoneBrush === 'inspect'
      ? 'Toca colonos, mesas u objetos para abrir su manual'
      : dragShape === 'line'
        ? 'Arrastra en línea recta estilo RimWorld'
        : dragShape === 'rect'
          ? 'Arrastra un rectángulo sobre el mapa'
          : 'Toca la loseta destino para emplazar';

  return (
    <div className="flex flex-col gap-1.5">
      {/* Cabecera de pestañas + botón explícito de Inspeccionar */}
      <div className="flex items-center justify-between gap-1.5 overflow-x-auto [scrollbar-width:none]">
        <div className="flex items-center gap-1 shrink-0" role="tablist" aria-label="Categorías de herramientas">
          <button
            type="button"
            data-testid="brush-inspect"
            onClick={() => onChangeZoneBrush('inspect')}
            aria-pressed={zoneBrush === 'inspect'}
            title="Modo Inspección: explora la cámara o toca objetos, muros y colonos"
            className={`rounded px-2 sm:px-2.5 py-1 text-[11px] font-semibold flex items-center gap-1 cursor-pointer min-h-[32px] whitespace-nowrap border transition shrink-0 ${
              zoneBrush === 'inspect'
                ? 'bg-[#2a382e] text-[#f0eadb] border-[#8bc27a]'
                : 'engine-btn text-[#b8c4b4]'
            }`}
          >
            <MousePointerClick className="w-3.5 h-3.5" />
            <span>Inspeccionar</span>
          </button>

          <span className="w-px h-4 bg-[#35423d] mx-0.5 shrink-0" aria-hidden="true" />

          {BRUSH_CATEGORIES.map((cat) => {
            const selectedTab = activeTab === cat.id;
            const hasActiveBrush = zoneBrush !== 'inspect' && getCategoryForBrush(zoneBrush) === cat.id;
            return (
              <button
                key={cat.id}
                type="button"
                role="tab"
                data-testid={`brush-tab-${cat.id}`}
                aria-selected={selectedTab}
                onClick={() => setActiveTab(cat.id)}
                className={`rounded px-2 sm:px-2.5 py-1 text-[11px] font-semibold cursor-pointer min-h-[32px] whitespace-nowrap border transition shrink-0 ${
                  selectedTab
                    ? 'bg-[#25302c] text-[#f0eadb] border-[#e5b869]'
                    : hasActiveBrush
                      ? 'bg-[#1d2622] text-[#e5b869] border-[#7e6a3d]'
                      : 'engine-btn text-[#9ead9d]'
                }`}
              >
                {cat.label}
              </button>
            );
          })}
        </div>

        <span className="hidden lg:inline text-[10px] font-mono-num text-[#93a493] truncate">
          {dragHint}
        </span>
      </div>

      {/* Sub-barra contextual únicamente cuando se elige Cultivo o Plantar brotes */}
      {zoneBrush === 'add_farm' && (
        <div
          data-testid="farm-crop-picker"
          className="flex flex-wrap items-center gap-1.5 pt-1 border-t border-[#35423d] text-[11px]"
        >
          <span className="text-[#a8c28c] font-semibold">Semilla:</span>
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
                className={`rounded px-2 py-1 text-xs font-semibold border transition cursor-pointer ${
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
              Sin semillas: corta arbustos o cosecha
            </span>
          )}
        </div>
      )}

      {zoneBrush === 'plant_tree' && (
        <div
          data-testid="sapling-plant-banner"
          className="flex flex-wrap items-center justify-between gap-2 pt-1 border-t border-[#35423d] text-[11px]"
        >
          <span className="text-[#95cf73] font-semibold">
            Zona forestal persistente · Brotes: {Math.round(treeSaplings)}
          </span>
          <span className="text-[#b8c4b4] font-mono-num">
            {treeSaplings > 0
              ? 'Pequeño → Mediano → Grande (se replanta tras talar)'
              : 'Tala árboles adultos para conseguir brotes'}
          </span>
        </div>
      )}

      {(zoneBrush === 'build_bench' || zoneBrush === 'build_mason_bench') && (
        <div
          data-testid="bench-rotation-banner"
          className="flex flex-wrap items-center justify-between gap-2 pt-1 border-t border-[#35423d] text-[11px]"
        >
          <span className="text-[#e5b869] font-semibold font-mono-num">
            Orientación al emplazar: {formatBenchRotationLabel(benchRotation)}
          </span>
          <button
            type="button"
            data-testid="btn-rotate-preview"
            onClick={onRotatePreview}
            title="Rotar 90° antes de colocar (tecla R)"
            className="engine-btn rounded px-2 py-1 text-[11px] font-semibold flex items-center gap-1 cursor-pointer min-h-[28px]"
          >
            <RotateCw className="w-3.5 h-3.5 text-[#e5b869]" />
            <span>Rotar 90° (R)</span>
          </button>
        </div>
      )}

      {/* Única fila horizontal desplazable de herramientas según la pestaña activa */}
      <div
        data-testid="brush-active-row"
        className="flex flex-nowrap items-center gap-1 sm:gap-1.5 overflow-x-auto [scrollbar-width:none] pt-0.5"
      >
        {activeTab === 'construir' && (
          <>
            <button
              type="button"
              data-testid="brush-build-wall"
              onClick={() => toggleBrush('build_wall')}
              aria-pressed={zoneBrush === 'build_wall'}
              title={`Arrastra para trazar pared de troncos (${WOOD_WALL_COST} madera por loseta)`}
              className={`rounded px-2 py-1.5 text-[11px] sm:text-xs font-semibold flex items-center gap-1 cursor-pointer min-h-[36px] sm:min-h-[38px] whitespace-nowrap shrink-0 border transition ${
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
              onClick={() => toggleBrush('build_door')}
              aria-pressed={zoneBrush === 'build_door'}
              title={`Arrastra o toca para poner puerta (1 puerta portátil o ${WOOD_DOOR_PLANK_COST} tablones)`}
              className={`rounded px-2 py-1.5 text-[11px] sm:text-xs font-semibold flex items-center gap-1 cursor-pointer min-h-[36px] sm:min-h-[38px] whitespace-nowrap shrink-0 border transition ${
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
              onClick={() => toggleBrush('build_floor')}
              aria-pressed={zoneBrush === 'build_floor'}
              title={`Arrastra rectángulo de suelo de tablones (${PLANK_FLOOR_COST} tablones · +25% paso)`}
              className={`rounded px-2 py-1.5 text-[11px] sm:text-xs font-semibold flex items-center gap-1 cursor-pointer min-h-[36px] sm:min-h-[38px] whitespace-nowrap shrink-0 border transition ${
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
              onClick={() => toggleBrush('build_bench')}
              aria-pressed={zoneBrush === 'build_bench'}
              title={`Colocar Mesa del Carpintero (${WOOD_BENCH_COST} madera) para elaborar tablones y utensilios`}
              className={`rounded px-2 py-1.5 text-[11px] sm:text-xs font-semibold flex items-center gap-1 cursor-pointer min-h-[36px] sm:min-h-[38px] whitespace-nowrap shrink-0 border transition ${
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
              data-testid="brush-build-mason"
              onClick={() => toggleBrush('build_mason_bench')}
              aria-pressed={zoneBrush === 'build_mason_bench'}
              title={`Colocar Mesa de Cantero (${MASON_BENCH_STONE_COST} piedra) para tallar ladrillos, hornos y estatuas`}
              className={`rounded px-2 py-1.5 text-[11px] sm:text-xs font-semibold flex items-center gap-1 cursor-pointer min-h-[36px] sm:min-h-[38px] whitespace-nowrap shrink-0 border transition ${
                zoneBrush === 'build_mason_bench'
                  ? 'bg-[#6e7b84] text-[#f4f6f7] border-[#bac6ce]'
                  : 'engine-btn'
              }`}
            >
              <IconMasonBench />
              <span>Cantero ({MASON_BENCH_STONE_COST}P)</span>
            </button>

            <button
              type="button"
              data-testid="brush-build-furnace"
              onClick={() => toggleBrush('build_furnace')}
              aria-pressed={zoneBrush === 'build_furnace'}
              title="Colocar Horno de piedra (requiere 1 Horno portátil fabricado en Mesa de Cantero · +10% descanso)"
              className={`rounded px-2 py-1.5 text-[11px] sm:text-xs font-semibold flex items-center gap-1 cursor-pointer min-h-[36px] sm:min-h-[38px] whitespace-nowrap shrink-0 border transition ${
                zoneBrush === 'build_furnace'
                  ? 'bg-[#b35c2a] text-[#fff3e8] border-[#f3a668]'
                  : 'engine-btn'
              }`}
            >
              <IconFurnace />
              <span>Horno (1 Obj)</span>
            </button>

            <button
              type="button"
              data-testid="brush-build-statue"
              onClick={() => toggleBrush('build_statue')}
              aria-pressed={zoneBrush === 'build_statue'}
              title="Erigir Estatua tallada (requiere 1 Estatua portátil fabricada en Mesa de Cantero · +12% moral cercana)"
              className={`rounded px-2 py-1.5 text-[11px] sm:text-xs font-semibold flex items-center gap-1 cursor-pointer min-h-[36px] sm:min-h-[38px] whitespace-nowrap shrink-0 border transition ${
                zoneBrush === 'build_statue'
                  ? 'bg-[#697780] text-[#f3f7fa] border-[#c4d0d8]'
                  : 'engine-btn'
              }`}
            >
              <IconStatue />
              <span>Estatua (1 Obj)</span>
            </button>
          </>
        )}

        {activeTab === 'zonas' && (
          <>
            <button
              type="button"
              data-testid="brush-add-zone"
              onClick={() => toggleBrush('add_zone')}
              aria-pressed={zoneBrush === 'add_zone'}
              title="Arrastra un rectángulo de zona de almacenamiento"
              className={`rounded px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[38px] sm:min-h-[40px] whitespace-nowrap shrink-0 border transition ${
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
              data-testid="brush-add-farm"
              onClick={() => toggleBrush('add_farm')}
              aria-pressed={zoneBrush === 'add_farm'}
              title="Arrastra parcelas de cultivo (Papas o Zanahorias)"
              className={`rounded px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[38px] sm:min-h-[40px] whitespace-nowrap shrink-0 border transition ${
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
              data-testid="brush-plant-tree"
              onClick={() => toggleBrush('plant_tree')}
              aria-pressed={zoneBrush === 'plant_tree'}
              title={`Arrastra una zona persistente de siembra forestal (${Math.round(treeSaplings)} brotes disponibles)`}
              className={`rounded px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[38px] sm:min-h-[40px] whitespace-nowrap shrink-0 border transition ${
                zoneBrush === 'plant_tree'
                  ? 'bg-[#4f7c43] text-[#f2f7ed] border-[#98d47b]'
                  : 'engine-btn'
              }`}
            >
              <IconSapling />
              <span>Plantar ({Math.round(treeSaplings)})</span>
            </button>

            <button
              type="button"
              data-testid="brush-remove-zone"
              onClick={() => toggleBrush('remove_zone')}
              aria-pressed={zoneBrush === 'remove_zone'}
              title="Arrastra un rectángulo para borrar zonas, planos o desmarcar órdenes"
              className={`rounded px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[38px] sm:min-h-[40px] whitespace-nowrap shrink-0 border transition ${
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
              title="Crear zona de almacenamiento 3×2 aleatoria"
              className="engine-btn rounded px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[38px] sm:min-h-[40px] whitespace-nowrap shrink-0"
            >
              <Shuffle className="w-3.5 h-3.5 text-[#e5b869]" />
              <span>Almacén aleatorio</span>
            </button>
          </>
        )}

        {activeTab === 'ordenes' && (
          <>
            <button
              type="button"
              data-testid="brush-designate-chop"
              onClick={() => toggleBrush('designate_chop')}
              aria-pressed={zoneBrush === 'designate_chop'}
              title="Arrastra un recuadro sobre árboles para talar"
              className={`rounded px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[38px] sm:min-h-[40px] whitespace-nowrap shrink-0 border transition ${
                zoneBrush === 'designate_chop'
                  ? 'bg-[#d48b38] text-[#121514] border-[#f0c078]'
                  : 'engine-btn'
              }`}
            >
              <Axe className="w-3.5 h-3.5" />
              <span>Talar árboles</span>
            </button>

            <button
              type="button"
              data-testid="brush-designate-mine"
              onClick={() => toggleBrush('designate_mine')}
              aria-pressed={zoneBrush === 'designate_mine'}
              title="Arrastra un recuadro sobre vetas rocosas o de carbón para minar"
              className={`rounded px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[38px] sm:min-h-[40px] whitespace-nowrap shrink-0 border transition ${
                zoneBrush === 'designate_mine'
                  ? 'bg-[#4c9cb8] text-[#0e1518] border-[#8cd6ee]'
                  : 'engine-btn'
              }`}
            >
              <Pickaxe className="w-3.5 h-3.5" />
              <span>Minar vetas</span>
            </button>

            <button
              type="button"
              data-testid="brush-designate-cut"
              onClick={() => toggleBrush('designate_cut')}
              aria-pressed={zoneBrush === 'designate_cut'}
              title="Arrastra un recuadro sobre arbustos para recolectar palos, bayas y semillas"
              className={`rounded px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[38px] sm:min-h-[40px] whitespace-nowrap shrink-0 border transition ${
                zoneBrush === 'designate_cut'
                  ? 'bg-[#4e7a48] text-[#f3f5ea] border-[#96cf86]'
                  : 'engine-btn'
              }`}
            >
              <Scissors className="w-3.5 h-3.5" />
              <span>Cortar arbustos</span>
            </button>
          </>
        )}
      </div>
    </div>
  );
}
