// HudTopBar.tsx — Barra superior del HUD con resumen interactivo de recursos, bioma vivo y menú compacto en móvil.

import { useState } from 'react';
import {
  ChevronDown,
  Droplets,
  FileCode2,
  Image as ImageIcon,
  MoreHorizontal,
  Pause,
  Volume2,
  VolumeX,
  X,
  ZoomIn,
  ZoomOut,
} from 'lucide-react';
import { ColonyHudSnapshot, formatDayPhaseLabel, formatSeedSummary } from '../../engine/gameState';
import {
  IconBerry,
  IconBricks,
  IconCoal,
  IconColonist,
  IconCrown,
  IconFocus,
  IconPlank,
  IconSapling,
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

/** Muestra el resumen de recursos clicable (abre inventario completo), líder y controles compactos adaptados a móvil/escritorio. */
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
  const [resourceOpen, setResourceOpen] = useState(false);
  const [moreOpen, setMoreOpen] = useState(false);

  const dayPhase = formatDayPhaseLabel(hud.timeOfDay);

  return (
    <div className="relative flex items-start justify-between gap-1.5 sm:gap-2">
      {/* Izquierda: Barra de recursos clicable + líder */}
      <div className="relative pointer-events-auto min-w-0 max-w-fit">
        <div className="engine-panel rounded-lg px-2 sm:px-3 py-1 flex items-center gap-1.5 sm:gap-2.5">
          <button
            type="button"
            data-testid="btn-resource-summary"
            onClick={() => {
              setMoreOpen(false);
              setResourceOpen((o) => !o);
            }}
            aria-expanded={resourceOpen}
            aria-label="Abrir resumen completo de recursos"
            title="Toca para ver el detalle completo de todos los recursos y almacenes"
            className="flex flex-wrap items-center gap-x-2 sm:gap-x-2.5 gap-y-0.5 text-left cursor-pointer rounded px-1 py-0.5 hover:bg-[#1e2623] transition min-w-0"
          >
            <div className="hidden lg:flex flex-col pr-2.5 border-r border-[#35423d] leading-tight shrink-0">
              <span className="font-display text-xs font-bold text-[#f0eadb] truncate max-w-[165px]">
                {hud.colonyName}
              </span>
              <span
                data-testid="camera-biome-label"
                className="font-mono-num text-[10px] text-[#98a898] truncate max-w-[215px]"
              >
                {hud.cameraBiome || hud.biomeName} · {hud.gridW}×{hud.gridH} · C{hud.cycle} {dayPhase}
              </span>
            </div>

            <span className="flex items-center gap-1 shrink-0" title="Madera total">
              <IconWood />
              <span className="font-mono-num text-xs sm:text-sm font-bold text-[#e5b869]">
                {Math.round(hud.wood)}
              </span>
            </span>
            <span className="flex items-center gap-1 shrink-0" title="Tablones">
              <IconPlank />
              <span
                data-testid="hud-planks-count"
                className="font-mono-num text-xs sm:text-sm font-bold text-[#e2b478]"
              >
                {Math.round(hud.planks)}
              </span>
            </span>
            <span className="hidden sm:flex items-center gap-1 shrink-0" title="Palos">
              <IconSticks />
              <span
                data-testid="hud-sticks-count"
                className="font-mono-num text-xs sm:text-sm font-bold text-[#d4a66a]"
              >
                {Math.round(hud.sticks)}
              </span>
            </span>
            <span className="flex items-center gap-1 shrink-0" title="Piedra">
              <IconStone />
              <span className="font-mono-num text-xs sm:text-sm font-bold text-[#c9d2d4]">
                {Math.round(hud.stone)}
              </span>
            </span>
            <span className="flex items-center gap-1 shrink-0" title="Carbón mineral">
              <IconCoal />
              <span
                data-testid="hud-coal-count"
                className="font-mono-num text-xs sm:text-sm font-bold text-[#a8b3bd]"
              >
                {Math.round(hud.coal)}
              </span>
            </span>
            <span className="hidden sm:flex items-center gap-1 shrink-0" title="Ladrillos de piedra">
              <IconBricks />
              <span
                data-testid="hud-bricks-count"
                className="font-mono-num text-xs sm:text-sm font-bold text-[#b8c4ca]"
              >
                {Math.round(hud.stoneBricks)}
              </span>
            </span>
            <span className="flex items-center gap-1 shrink-0" title="Alimento total">
              <IconBerry />
              <span className="font-mono-num text-xs sm:text-sm font-bold text-[#ea7a72]">
                {Math.round(hud.food)}
              </span>
            </span>
            <span className="hidden md:flex items-center gap-1 shrink-0" title="Semillas (Papas · Zanahorias)">
              <IconSeeds />
              <span
                data-testid="hud-seeds-count"
                className="font-mono-num text-[11px] sm:text-xs font-bold text-[#a9d483] whitespace-nowrap"
              >
                {formatSeedSummary(hud.potatoSeeds, hud.carrotSeeds)}
              </span>
            </span>
            <span className="hidden md:flex items-center gap-1 shrink-0" title="Brotes de árbol">
              <IconSapling />
              <span
                data-testid="hud-saplings-count"
                className="font-mono-num text-[11px] sm:text-xs font-bold text-[#8fd174] whitespace-nowrap"
              >
                {Math.round(hud.treeSaplings)}
              </span>
            </span>
            <ChevronDown
              className={`w-3.5 h-3.5 text-[#98a898] shrink-0 transition-transform ${
                resourceOpen ? 'rotate-180 text-[#e5b869]' : ''
              }`}
            />
          </button>

          <button
            type="button"
            data-testid="hud-leader-badge"
            onClick={onSelectLeader}
            title={`Líder: ${hud.leader.name} (${hud.leader.criterionLabel}) · Clic para centrar cámara`}
            className="hidden md:inline-flex items-center gap-1 border-l border-[#35423d] pl-2 text-[11px] font-semibold text-[#f5da88] hover:text-white cursor-pointer whitespace-nowrap shrink-0"
          >
            <IconCrown />
            <span className="truncate max-w-[72px] lg:max-w-[92px]">{hud.leader.name}</span>
          </button>

          <div
            className="hidden sm:flex items-center gap-1 border-l border-[#35423d] pl-2 whitespace-nowrap shrink-0"
            title="Colonos autónomos"
          >
            <IconColonist />
            <span className="font-mono-num text-xs sm:text-sm font-bold text-[#e8e3d5]">
              {hud.colonists}
            </span>
          </div>

          {hud.thirstyColonists > 0 && (
            <div
              data-testid="hud-thirst-alert"
              className="flex items-center gap-1 border-l border-[#35423d] pl-2 whitespace-nowrap shrink-0 text-[#67c4d6]"
              title={`${hud.thirstyColonists} colono(s) con sed buscando agua dulce en el río`}
            >
              <Droplets className="w-3.5 h-3.5" />
              <span className="font-mono-num text-xs font-bold">{hud.thirstyColonists}</span>
            </div>
          )}
        </div>

        {/* Popover desplegable con nombres completos de cada recurso y objeto */}
        {resourceOpen && (
          <div
            data-testid="resource-summary-popover"
            role="dialog"
            aria-label="Resumen de recursos de la colonia"
            className="absolute left-0 top-full mt-1.5 z-40 engine-panel rounded-xl p-3 w-[min(92vw,420px)] max-h-[calc(100dvh-110px)] overflow-y-auto shadow-2xl"
          >
            <div className="flex items-center justify-between gap-2 pb-2 mb-2 border-b border-[#35423d]">
              <div className="min-w-0">
                <h3 className="font-display text-sm font-bold text-[#f0eadb] truncate">
                  Resumen de Recursos · {hud.colonyName}
                </h3>
                <p className="font-mono-num text-[10px] text-[#98a898] truncate">
                  {hud.cameraBiome || hud.biomeName} · Ciclo {hud.cycle} ({dayPhase}) · {hud.colonists} colonos
                </p>
              </div>
              <button
                type="button"
                onClick={() => setResourceOpen(false)}
                aria-label="Cerrar resumen de recursos"
                className="engine-btn rounded p-1.5 cursor-pointer min-h-[28px] min-w-[28px] flex items-center justify-center shrink-0"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-2 text-[11px]">
              <div className="bg-[#111615] border border-[#2a3531] rounded-lg p-2 flex flex-col gap-1">
                <span className="text-[10px] font-bold uppercase tracking-wider text-[#e5b869]">
                  Materias Primas
                </span>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Madera total</span>
                  <span className="font-mono-num font-bold text-[#e5b869]">{Math.round(hud.wood)}</span>
                </div>
                <div className="text-[10px] text-[#93a493] font-mono-num flex flex-wrap gap-x-2">
                  <span>Roble:{Math.round(hud.woodOak)}</span>
                  <span>Pino:{Math.round(hud.woodPine)}</span>
                  <span>Sauce:{Math.round(hud.woodWillow)}</span>
                  <span>Palma:{Math.round(hud.woodPalm)}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Palos</span>
                  <span className="font-mono-num font-bold text-[#d4a66a]">{Math.round(hud.sticks)}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Piedra</span>
                  <span className="font-mono-num font-bold text-[#c9d2d4]">{Math.round(hud.stone)}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Carbón mineral</span>
                  <span className="font-mono-num font-bold text-[#a8b3bd]">{Math.round(hud.coal)}</span>
                </div>
              </div>

              <div className="bg-[#111615] border border-[#2a3531] rounded-lg p-2 flex flex-col gap-1">
                <span className="text-[10px] font-bold uppercase tracking-wider text-[#9fd474]">
                  Alimento y Flora
                </span>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Alimento total</span>
                  <span className="font-mono-num font-bold text-[#ea7a72]">{Math.round(hud.food)}</span>
                </div>
                <div className="flex justify-between text-[10px] text-[#9fb09e] font-mono-num">
                  <span>Papas: {Math.round(hud.potatoes)}</span>
                  <span>Zanahorias: {Math.round(hud.carrots)}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Semillas (Papa / Zanahoria)</span>
                  <span className="font-mono-num font-bold text-[#a9d483]">
                    {formatSeedSummary(hud.potatoSeeds, hud.carrotSeeds)}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Brotes de árbol</span>
                  <span className="font-mono-num font-bold text-[#8fd174]">
                    {Math.round(hud.treeSaplings)} ({hud.plantedSaplings} creciendo)
                  </span>
                </div>
                <div className="flex justify-between text-[10px] text-[#93a493] font-mono-num">
                  <span>Almacén: {hud.storedItems} ({hud.storageCells} cel.)</span>
                  <span>Piso: {hud.looseItems}</span>
                </div>
                <div className="flex justify-between text-[10px] text-[#67c4d6] font-mono-num">
                  <span>Ríos dulces: {hud.riverTiles} cel.</span>
                  <span>Con sed: {hud.thirstyColonists}</span>
                </div>
              </div>

              <div className="sm:col-span-2 bg-[#111615] border border-[#2a3531] rounded-lg p-2 grid grid-cols-2 sm:grid-cols-4 gap-x-3 gap-y-1">
                <span className="col-span-2 sm:col-span-4 text-[10px] font-bold uppercase tracking-wider text-[#b8c4ca]">
                  Elaborados y Estructuras Portátiles
                </span>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Tablones</span>
                  <span className="font-mono-num font-bold text-[#e2b478]">{Math.round(hud.planks)}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Ladrillos</span>
                  <span className="font-mono-num font-bold text-[#b8c4ca]">{Math.round(hud.stoneBricks)}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Hornos port.</span>
                  <span className="font-mono-num font-bold text-[#f3a668]">{Math.round(hud.craftedFurnaces)}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Estatuas port.</span>
                  <span className="font-mono-num font-bold text-[#c4d0d8]">{Math.round(hud.craftedStatues)}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Puertas port.</span>
                  <span className="font-mono-num font-bold text-[#e5b869]">{Math.round(hud.craftedDoors)}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Vasos</span>
                  <span className="font-mono-num font-bold text-[#d4be94]">{Math.round(hud.cups)}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Cubos riego</span>
                  <span className="font-mono-num font-bold text-[#6cb99b]">{Math.round(hud.buckets)}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-[#cbd4cb]">Barriles</span>
                  <span className="font-mono-num font-bold text-[#c89660]">{Math.round(hud.barrels)}</span>
                </div>
              </div>
            </div>
          </div>
        )}
      </div>

      {/* Derecha: Controles esenciales + Más en móvil / barra completa en escritorio */}
      <div className="relative engine-panel rounded-lg p-1 flex items-center gap-0.5 sm:gap-1 pointer-events-auto shrink-0">
        <button
          type="button"
          onClick={onToggleSpeed}
          aria-label="Cambiar velocidad"
          title="Velocidad de simulación"
          className="engine-btn rounded px-2 sm:px-2.5 py-1.5 text-xs font-mono-num font-semibold cursor-pointer min-h-[34px] sm:min-h-[40px] whitespace-nowrap"
        >
          {speed}x
        </button>

        <div className="hidden lg:flex items-center gap-1">
          <button
            type="button"
            onClick={() => onZoomDelta(-0.2)}
            aria-label="Alejar cámara"
            title="Alejar cámara"
            className="engine-btn rounded p-2 cursor-pointer min-h-[40px] min-w-[40px] flex items-center justify-center"
          >
            <ZoomOut className="w-4 h-4" />
          </button>
          <button
            type="button"
            onClick={() => onZoomDelta(0.2)}
            aria-label="Acercar cámara"
            title="Acercar cámara"
            className="engine-btn rounded p-2 cursor-pointer min-h-[40px] min-w-[40px] flex items-center justify-center"
          >
            <ZoomIn className="w-4 h-4" />
          </button>
        </div>

        <button
          type="button"
          data-testid="btn-open-focus"
          onClick={() => {
            setMoreOpen(false);
            onOpenFocus();
          }}
          aria-label="Árbol de Enfoque y Liderazgo"
          title="Árbol de Enfoque y elección del Líder"
          className="engine-btn rounded px-2 sm:px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] sm:min-h-[40px] whitespace-nowrap"
        >
          <IconFocus />
          <span className="hidden lg:inline">Enfoque</span>
        </button>

        <div className="hidden lg:flex items-center gap-1">
          <button
            type="button"
            onClick={onOpenAtlas}
            aria-label="Ver Atlas PNG"
            title="Atlas Pixel Art .PNG"
            className="engine-btn rounded px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[40px] whitespace-nowrap"
          >
            <ImageIcon className="w-4 h-4 text-[#8bc27a]" />
            <span>Atlas PNG</span>
          </button>
          <button
            type="button"
            onClick={onOpenLua}
            aria-label="Editor Lua 5.5"
            title="IA Lua 5.5.1"
            className="engine-btn rounded px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[40px] whitespace-nowrap"
          >
            <FileCode2 className="w-4 h-4 text-[#e5b869]" />
            <span>Lua 5.5</span>
          </button>
        </div>

        {/* Botón Más para pantallas compactas/móvil horizontal */}
        <button
          type="button"
          data-testid="btn-hud-more"
          onClick={() => {
            setResourceOpen(false);
            setMoreOpen((o) => !o);
          }}
          aria-expanded={moreOpen}
          aria-label="Más herramientas del motor"
          title="Zoom, Atlas PNG y Lua 5.5"
          className="lg:hidden engine-btn rounded px-2 py-1.5 text-xs font-semibold flex items-center gap-1 cursor-pointer min-h-[34px] whitespace-nowrap"
        >
          <MoreHorizontal className="w-4 h-4" />
          <span className="hidden sm:inline">Más</span>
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

        {moreOpen && (
          <div
            data-testid="hud-more-popover"
            className="lg:hidden absolute right-0 top-full mt-1.5 z-40 engine-panel rounded-xl p-1.5 flex flex-col gap-1 min-w-[168px] shadow-2xl"
          >
            <div className="flex items-center gap-1">
              <button
                type="button"
                onClick={() => onZoomDelta(-0.2)}
                aria-label="Alejar cámara"
                className="engine-btn rounded px-2 py-1.5 text-xs flex-1 flex items-center justify-center gap-1 cursor-pointer min-h-[36px]"
              >
                <ZoomOut className="w-3.5 h-3.5" />
                <span>Alejar</span>
              </button>
              <button
                type="button"
                onClick={() => onZoomDelta(0.2)}
                aria-label="Acercar cámara"
                className="engine-btn rounded px-2 py-1.5 text-xs flex-1 flex items-center justify-center gap-1 cursor-pointer min-h-[36px]"
              >
                <ZoomIn className="w-3.5 h-3.5" />
                <span>Acercar</span>
              </button>
            </div>
            <button
              type="button"
              onClick={() => {
                setMoreOpen(false);
                onOpenAtlas();
              }}
              className="engine-btn rounded px-2.5 py-1.5 text-xs font-semibold flex items-center gap-2 cursor-pointer min-h-[36px]"
            >
              <ImageIcon className="w-4 h-4 text-[#8bc27a]" />
              <span>Atlas PNG</span>
            </button>
            <button
              type="button"
              onClick={() => {
                setMoreOpen(false);
                onOpenLua();
              }}
              className="engine-btn rounded px-2.5 py-1.5 text-xs font-semibold flex items-center gap-2 cursor-pointer min-h-[36px]"
            >
              <FileCode2 className="w-4 h-4 text-[#e5b869]" />
              <span>Editor Lua 5.5</span>
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
