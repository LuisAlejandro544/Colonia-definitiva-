// HudTopBar.tsx — Barra superior del HUD con bioma vivo bajo la cámara, reservas del almacén y controles del motor.

import {
  FileCode2,
  Image as ImageIcon,
  Pause,
  Volume2,
  VolumeX,
  ZoomIn,
  ZoomOut,
} from 'lucide-react';
import { ColonyHudSnapshot, formatDayPhaseLabel, formatSeedSummary } from '../../engine/gameState';
import {
  IconBerry,
  IconColonist,
  IconCrown,
  IconFocus,
  IconPlank,
  IconSeeds,
  IconSticks,
  IconStone,
  IconWood,
} from '../GameIcons';

interface HudTopBarProps {
  hud: ColonyHudSnapshot;
  speed: 1 | 2;
  muted: boolean;
  onToggleSpeed: () => void;
  onZoomDelta: (delta: number) => void;
  onSelectLeader: () => void;
  onOpenFocus: () => void;
  onOpenAtlas: () => void;
  onOpenLua: () => void;
  onToggleMute: () => void;
  onPause: () => void;
}

/** Muestra nombre de colonia, bioma, inventario almacenado/piso, semillas, líder y controles. */
export function HudTopBar({
  hud,
  speed,
  muted,
  onToggleSpeed,
  onZoomDelta,
  onSelectLeader,
  onOpenFocus,
  onOpenAtlas,
  onOpenLua,
  onToggleMute,
  onPause,
}: HudTopBarProps) {
  const dayPhase = formatDayPhaseLabel(hud.timeOfDay);
  const hasOrders =
    hud.designatedTrees > 0 ||
    hud.designatedOres > 0 ||
    hud.designatedShrubs > 0 ||
    hud.wallBlueprints > 0 ||
    hud.doorBlueprints > 0 ||
    hud.floorBlueprints > 0 ||
    hud.benchBlueprints > 0 ||
    hud.builtBenches > 0 ||
    hud.farmCells > 0;

  return (
    <div className="flex flex-wrap sm:flex-nowrap items-start justify-between gap-1.5 sm:gap-2">
      <div className="engine-panel rounded-lg px-2.5 sm:px-3 py-1.5 flex items-center gap-2 sm:gap-3 pointer-events-auto max-w-full min-w-0">
        <div className="hidden lg:flex flex-col pr-3 border-r border-[#35423d] leading-tight shrink-0">
          <span className="font-display text-xs font-bold text-[#f0eadb] truncate max-w-[180px]">
            {hud.colonyName}
          </span>
          <span
            data-testid="camera-biome-label"
            className="font-mono-num text-[10px] text-[#98a898] truncate max-w-[230px]"
          >
            {hud.cameraBiome || hud.biomeName} · {hud.gridW}×{hud.gridH} · C{hud.cycle} {dayPhase}
          </span>
        </div>

        <div
          className="flex items-center gap-1 sm:gap-1.5 shrink-0"
          title={`Madera total: ${Math.round(hud.wood)} (Roble: ${Math.round(hud.woodOak)}, Pino: ${Math.round(hud.woodPine)}, Sauce: ${Math.round(hud.woodWillow)}, Palma: ${Math.round(hud.woodPalm)})`}
        >
          <IconWood />
          <span className="font-mono-num text-xs sm:text-sm font-bold text-[#e5b869]">
            {Math.round(hud.wood)}
          </span>
        </div>
        <div
          className="flex items-center gap-1 sm:gap-1.5 shrink-0"
          title={`Tablones: ${Math.round(hud.planks)} · Vasos: ${Math.round(hud.cups)} · Cubos riego: ${Math.round(hud.buckets)} · Puertas: ${Math.round(hud.craftedDoors)} · Barriles: ${Math.round(hud.barrels)}`}
        >
          <IconPlank />
          <span
            data-testid="hud-planks-count"
            className="font-mono-num text-xs sm:text-sm font-bold text-[#e2b478]"
          >
            {Math.round(hud.planks)}
          </span>
        </div>
        <div
          className="flex items-center gap-1 sm:gap-1.5 shrink-0"
          title="Palos obtenidos de arbustos en almacén"
        >
          <IconSticks />
          <span
            data-testid="hud-sticks-count"
            className="font-mono-num text-xs sm:text-sm font-bold text-[#d4a66a]"
          >
            {Math.round(hud.sticks)}
          </span>
        </div>
        <div className="flex items-center gap-1 sm:gap-1.5 shrink-0" title="Piedra en almacén">
          <IconStone />
          <span className="font-mono-num text-xs sm:text-sm font-bold text-[#c9d2d4]">
            {Math.round(hud.stone)}
          </span>
        </div>
        <div
          className="flex items-center gap-1 sm:gap-1.5 shrink-0"
          title={`Alimento total en almacén (Papas: ${Math.round(hud.potatoes)}, Zanahorias: ${Math.round(hud.carrots)})`}
        >
          <IconBerry />
          <span className="font-mono-num text-xs sm:text-sm font-bold text-[#ea7a72]">
            {Math.round(hud.food)}
          </span>
        </div>
        {(hud.potatoes > 0 || hud.carrots > 0 || hud.farmCells > 0) && (
          <div
            className="hidden sm:flex items-center gap-1.5 text-[11px] font-mono-num text-[#b8c4b4] shrink-0"
            title="Papas y Zanahorias almacenadas"
          >
            <span className="text-[#8bc27a]">P:{Math.round(hud.potatoes)}</span>
            <span className="text-[#e59246]">Z:{Math.round(hud.carrots)}</span>
          </div>
        )}
        <div
          className="flex items-center gap-1 sm:gap-1.5 shrink-0"
          title={`Semillas disponibles para sembrar · Papas: ${Math.round(hud.potatoSeeds)}, Zanahorias: ${Math.round(hud.carrotSeeds)}`}
        >
          <IconSeeds />
          <span
            data-testid="hud-seeds-count"
            className="font-mono-num text-[11px] sm:text-xs font-bold text-[#a9d483] whitespace-nowrap"
          >
            {formatSeedSummary(hud.potatoSeeds, hud.carrotSeeds)}
          </span>
        </div>

        <button
          type="button"
          data-testid="hud-leader-badge"
          onClick={onSelectLeader}
          title={`Líder: ${hud.leader.name} (${hud.leader.criterionLabel}) · Clic para centrar cámara`}
          className="hidden md:inline-flex items-center gap-1 border-l border-[#35423d] pl-2.5 text-[11px] font-semibold text-[#f5da88] hover:text-white cursor-pointer whitespace-nowrap shrink-0"
        >
          <IconCrown />
          <span className="truncate max-w-[96px]">{hud.leader.name}</span>
          <span className="hidden 2xl:inline text-[#b8c4b4] font-normal">
            · {hud.leader.criterionLabel}
          </span>
        </button>

        <div
          className="hidden sm:flex items-center gap-1.5 border-l border-[#35423d] pl-2.5 whitespace-nowrap shrink-0"
          title="Colonos autónomos"
        >
          <IconColonist />
          <span className="font-mono-num text-xs sm:text-sm font-bold text-[#e8e3d5]">
            {hud.colonists}
          </span>
        </div>
        <div className="hidden xl:flex items-center gap-2 border-l border-[#35423d] pl-3 text-[11px] font-mono-num text-[#a5b3a3] whitespace-nowrap shrink-0">
          <span>Almacén {hud.storedItems}</span>
          <span>·</span>
          <span>Piso {hud.looseItems}</span>
          {(hud.cups > 0 || hud.buckets > 0 || hud.barrels > 0 || hud.craftedDoors > 0) && (
            <>
              <span>·</span>
              <span className="text-[#d4be94]">
                V:{hud.cups} Cb:{hud.buckets} Pt:{hud.craftedDoors} Br:{hud.barrels}
              </span>
            </>
          )}
          {hasOrders && (
            <>
              <span>·</span>
              <span className="text-[#e5b869]">
                {hud.designatedTrees}T/{hud.designatedOres}M/{hud.designatedShrubs}A · {hud.builtWalls}Mr/{hud.builtDoors}Pt/{hud.builtFloors}Sl · {hud.builtBenches}Ms
              </span>
            </>
          )}
        </div>
      </div>

      {/* Controles del motor */}
      <div className="engine-panel rounded-lg p-1 flex flex-wrap items-center gap-0.5 sm:gap-1 pointer-events-auto max-w-full shrink-0">
        <button
          type="button"
          onClick={onToggleSpeed}
          aria-label="Cambiar velocidad"
          title="Velocidad de simulación"
          className="engine-btn rounded px-2 sm:px-2.5 py-1.5 text-xs font-mono-num font-semibold cursor-pointer min-h-[34px] sm:min-h-[40px] whitespace-nowrap"
        >
          {speed}x
        </button>
        <button
          type="button"
          onClick={() => onZoomDelta(-0.2)}
          aria-label="Alejar cámara"
          title="Alejar cámara"
          className="engine-btn rounded p-2 cursor-pointer min-h-[34px] min-w-[34px] sm:min-h-[40px] sm:min-w-[40px] flex items-center justify-center"
        >
          <ZoomOut className="w-4 h-4" />
        </button>
        <button
          type="button"
          onClick={() => onZoomDelta(0.2)}
          aria-label="Acercar cámara"
          title="Acercar cámara"
          className="engine-btn rounded p-2 cursor-pointer min-h-[34px] min-w-[34px] sm:min-h-[40px] sm:min-w-[40px] flex items-center justify-center"
        >
          <ZoomIn className="w-4 h-4" />
        </button>
        <button
          type="button"
          data-testid="btn-open-focus"
          onClick={onOpenFocus}
          aria-label="Árbol de Enfoque y Liderazgo"
          title="Árbol de Enfoque y elección del Líder"
          className="engine-btn rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] sm:min-h-[40px] whitespace-nowrap"
        >
          <IconFocus />
          <span className="hidden lg:inline">Enfoque</span>
        </button>
        <button
          type="button"
          onClick={onOpenAtlas}
          aria-label="Ver Atlas PNG"
          title="Atlas Pixel Art .PNG"
          className="engine-btn rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] sm:min-h-[40px] whitespace-nowrap"
        >
          <ImageIcon className="w-4 h-4 text-[#8bc27a]" />
          <span className="hidden lg:inline">Atlas PNG</span>
        </button>
        <button
          type="button"
          onClick={onOpenLua}
          aria-label="Editor Lua 5.5"
          title="IA Lua 5.5.1"
          className="engine-btn rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] sm:min-h-[40px] whitespace-nowrap"
        >
          <FileCode2 className="w-4 h-4 text-[#e5b869]" />
          <span className="hidden lg:inline">Lua 5.5</span>
        </button>
        <button
          type="button"
          onClick={onToggleMute}
          aria-label={muted ? 'Activar audio' : 'Silenciar audio'}
          title={muted ? 'Activar audio' : 'Silenciar audio'}
          className="engine-btn rounded p-2 cursor-pointer min-h-[34px] min-w-[34px] sm:min-h-[40px] sm:min-w-[40px] flex items-center justify-center"
        >
          {muted ? <VolumeX className="w-4 h-4 text-[#9aa79a]" /> : <Volume2 className="w-4 h-4" />}
        </button>
        <button
          type="button"
          onClick={onPause}
          aria-label="Pausar juego"
          title="Pausa [P]"
          className="engine-btn rounded p-2 cursor-pointer min-h-[34px] min-w-[34px] sm:min-h-[40px] sm:min-w-[40px] flex items-center justify-center"
        >
          <Pause className="w-4 h-4" />
        </button>
      </div>
    </div>
  );
}
