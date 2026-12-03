// GameHud.tsx — HUD perimetral para colonia autónoma estilo RimWorld (sin control de movimiento de colonos).
// Muestra reservas almacenadas (incluyendo papas/zanahorias), órdenes de paredes de madera, cultivos,
// inspector cerrable de colono y zona de cultivo, y pinceles de diseño en el mapa.

import {
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  Axe,
  BrickWall,
  ChevronRight,
  Eraser,
  FileCode2,
  Hammer,
  Image as ImageIcon,
  Layers,
  Pause,
  Pickaxe,
  Scissors,
  Shuffle,
  Sprout,
  Volume2,
  VolumeX,
  X,
  ZoomIn,
  ZoomOut,
} from 'lucide-react';
import {
  ALL_PROFESSIONS,
  CROP_OPTIONS,
  ColonyHudSnapshot,
  CropKindCode,
  WOOD_WALL_COST,
  ZoneBrushMode,
  canToggleProfession,
  formatDayPhaseLabel,
} from '../engine/gameState';
import { IconBerry, IconColonist, IconSticks, IconStone, IconWood } from './GameIcons';

interface GameHudProps {
  hud: ColonyHudSnapshot;
  speed: 1 | 2;
  muted: boolean;
  zoneBrush: ZoneBrushMode;
  selectedCrop: CropKindCode;
  onChangeZoneBrush: (mode: ZoneBrushMode) => void;
  onChangeSelectedCrop: (crop: CropKindCode) => void;
  onSelectFarmCrop: (tileIdx: number, crop: CropKindCode) => void;
  onRandomStorageZone: () => void;
  onCloseInspector: () => void;
  onToggleProfession: (colonistId: number, profCode: number) => void;
  onToggleSpeed: () => void;
  onZoomDelta: (delta: number) => void;
  onPanStep: (dx: number, dy: number) => void;
  onCycleColonist: () => void;
  onOpenAtlas: () => void;
  onOpenLua: () => void;
  onToggleMute: () => void;
  onPause: () => void;
}

export function GameHud({
  hud,
  speed,
  muted,
  zoneBrush,
  selectedCrop,
  onChangeZoneBrush,
  onChangeSelectedCrop,
  onSelectFarmCrop,
  onRandomStorageZone,
  onCloseInspector,
  onToggleProfession,
  onToggleSpeed,
  onZoomDelta,
  onPanStep,
  onCycleColonist,
  onOpenAtlas,
  onOpenLua,
  onToggleMute,
  onPause,
}: GameHudProps) {
  const dayPhase = formatDayPhaseLabel(hud.timeOfDay);
  const hasOrders =
    hud.designatedTrees > 0 ||
    hud.designatedOres > 0 ||
    hud.designatedShrubs > 0 ||
    hud.wallBlueprints > 0 ||
    hud.farmCells > 0;

  return (
    <div className="fixed inset-0 z-20 pointer-events-none flex flex-col justify-between p-2 sm:p-3.5">
      {/* FILA SUPERIOR: Colonia, Bioma y Almacén (izquierda) + Herramientas del motor (derecha) */}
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
            {hasOrders && (
              <>
                <span>·</span>
                <span className="text-[#e5b869]">
                  {hud.designatedTrees}T/{hud.designatedOres}M/{hud.designatedShrubs}A · {hud.wallBlueprints}P/{hud.builtWalls}Muros · {hud.farmCells}C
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

      {/* FILA INFERIOR: Inspectores cerrables + Órdenes/Zonas/Construcción/Cultivos (izq) y Cruceta cámara (der) */}
      <div className="flex items-end justify-between gap-1.5 sm:gap-2">
        <div className="engine-panel rounded-lg px-2.5 sm:px-3 py-2 flex flex-col gap-2 pointer-events-auto max-w-[calc(100vw-134px)] sm:max-w-3xl max-h-[calc(100dvh-96px)] overflow-y-auto">
          {hud.selected && (
            <div
              data-testid="colonist-inspector"
              className="flex flex-col gap-2 pb-2 border-b border-[#35423d]"
            >
              <div className="flex items-start justify-between gap-2">
                <div className="flex items-center gap-2 min-w-0">
                  <IconColonist />
                  <div className="min-w-0">
                    <div className="flex items-center gap-1.5 text-xs font-bold text-[#f0eadb] truncate">
                      <span>{hud.selected.name}</span>
                      <span className="text-[#91a192] font-normal">· {hud.selected.role}</span>
                    </div>
                    <div className="text-[11px] text-[#a8c28c] font-mono-num truncate">
                      {hud.selected.task} · {Math.round(hud.selected.energy * 100)}%
                    </div>
                    <div className="flex flex-wrap items-center gap-x-2 text-[10px] text-[#d8caa4] font-mono-num">
                      <span className="inline-flex items-center gap-1">
                        <Hammer className="w-3 h-3 text-[#e5b869]" />
                        {hud.selected.tool}
                      </span>
                      {hud.selected.carryingLabel && (
                        <span className="text-[#8bc27a]">
                          En mano: {hud.selected.carryingLabel} ({hud.selected.carrying})
                        </span>
                      )}
                    </div>
                  </div>
                </div>

                <div className="flex items-center gap-1 shrink-0">
                  <button
                    type="button"
                    onClick={onCycleColonist}
                    aria-label="Inspeccionar siguiente colono"
                    title="Inspeccionar siguiente colono"
                    className="engine-btn rounded p-1.5 cursor-pointer min-h-[30px] min-w-[30px] flex items-center justify-center"
                  >
                    <ChevronRight className="w-4 h-4" />
                  </button>
                  <button
                    type="button"
                    onClick={onCloseInspector}
                    aria-label="Cerrar menú de colono"
                    title="Cerrar menú de colono"
                    className="engine-btn rounded p-1.5 cursor-pointer min-h-[30px] min-w-[30px] flex items-center justify-center"
                  >
                    <X className="w-4 h-4" />
                  </button>
                </div>
              </div>

              {/* Profesiones asignadas (máximo 5) con nivel y puntos XP */}
              <div className="flex flex-col gap-1.5">
                <div className="flex items-center justify-between text-[10px] font-mono-num text-[#98a898]">
                  <span>
                    Profesiones ({hud.selected.professions.length}/{hud.selected.maxProfessions} máx.)
                  </span>
                  <span>Sube puntos trabajando</span>
                </div>

                <div className="grid grid-cols-1 sm:grid-cols-2 gap-1">
                  {hud.selected.professions.map((prof) => {
                    const pct = Math.min(100, Math.round((prof.xp / Math.max(1, prof.xpToNext)) * 100));
                    return (
                      <div
                        key={prof.code}
                        className="bg-[#121716] border border-[#2d3834] rounded px-2 py-1 flex flex-col gap-0.5"
                      >
                        <div className="flex items-center justify-between text-[10px] font-mono-num">
                          <span className="text-[#ede7d8] font-semibold">{prof.name}</span>
                          <span className="text-[#e5b869]">
                            Nv.{prof.level} · {prof.xp}/{prof.xpToNext}
                          </span>
                        </div>
                        <div className="w-full h-1 bg-[#1e2624] rounded-full overflow-hidden">
                          <div
                            className="h-full bg-[#8bc27a] transition-all"
                            style={{ width: `${pct}%` }}
                          />
                        </div>
                      </div>
                    );
                  })}
                </div>

                {/* Selector compacto de las 7 profesiones (tope 5 por colono) */}
                <div className="flex flex-wrap gap-1 pt-0.5">
                  {ALL_PROFESSIONS.map((def) => {
                    const active = hud.selected!.professions.some((p) => p.code === def.code);
                    const allowed = canToggleProfession(
                      hud.selected!.professions.length,
                      active,
                      hud.selected!.maxProfessions
                    );
                    return (
                      <button
                        key={def.code}
                        type="button"
                        disabled={!allowed}
                        onClick={() => onToggleProfession(hud.selected!.id, def.code)}
                        aria-pressed={active}
                        title={
                          active
                            ? `Quitar profesión ${def.label}`
                            : allowed
                              ? `Asignar profesión ${def.label}`
                              : 'Máximo 5 profesiones por colono'
                        }
                        className={`rounded px-1.5 py-0.5 text-[10px] font-medium border transition ${
                          active
                            ? 'bg-[#2a382e] border-[#8bc27a] text-[#e8f0e4] cursor-pointer'
                            : allowed
                              ? 'bg-[#151b1a] border-[#303c37] text-[#96a496] hover:border-[#62756a] cursor-pointer'
                              : 'bg-[#111514] border-[#232b28] text-[#55615a] cursor-not-allowed'
                        }`}
                      >
                        {active ? '✓ ' : '+ '}
                        {def.label}
                      </button>
                    );
                  })}
                </div>
              </div>
            </div>
          )}

          {/* Inspector de Zona de Cultivo seleccionada: permite cambiar entre Papas y Zanahorias */}
          {hud.selectedFarm && (
            <div
              data-testid="farm-inspector"
              className="flex flex-col gap-1.5 pb-2 border-b border-[#35423d]"
            >
              <div className="flex items-start justify-between gap-2">
                <div className="flex items-center gap-2 min-w-0">
                  <Sprout className="w-4 h-4 text-[#8bc27a] shrink-0" />
                  <div className="min-w-0">
                    <div className="text-xs font-bold text-[#f0eadb] truncate">
                      Zona de Cultivo · {hud.selectedFarm.cropName}
                    </div>
                    <div className="text-[11px] text-[#a8c28c] font-mono-num truncate">
                      {hud.selectedFarm.stageName} ({hud.selectedFarm.growthPct}%) · {hud.selectedFarm.zoneCells} parcela(s)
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
                  const isActive = hud.selectedFarm!.cropCode === crop.code;
                  return (
                    <button
                      key={crop.code}
                      type="button"
                      onClick={() => onSelectFarmCrop(hud.selectedFarm!.tileIdx, crop.code)}
                      aria-pressed={isActive}
                      className={`rounded px-2 py-1 text-xs font-semibold border transition cursor-pointer ${
                        isActive
                          ? 'bg-[#2a382e] border-[#8bc27a] text-[#f0eadb]'
                          : 'engine-btn'
                      }`}
                    >
                      {crop.label}
                    </button>
                  );
                })}
              </div>
            </div>
          )}

          {/* Selector de semilla cuando está activo el pincel Cultivo */}
          {zoneBrush === 'add_farm' && (
            <div
              data-testid="farm-crop-picker"
              className="flex flex-wrap items-center gap-1.5 pb-1.5 border-b border-[#35423d] text-[11px]"
            >
              <span className="text-[#a8c28c] font-semibold">Semilla a plantar:</span>
              {CROP_OPTIONS.map((crop) => {
                const active = selectedCrop === crop.code;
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
                    {crop.label}
                  </button>
                );
              })}
            </div>
          )}

          {/* Barra de Zonas, Paredes, Cultivos y Designaciones */}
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
        </div>

        {/* Cruceta compacta para mover la cámara libremente */}
        <div className="engine-panel rounded-lg p-1 grid grid-cols-3 gap-0.5 sm:gap-1 pointer-events-auto shrink-0">
          <div />
          <button
            type="button"
            onClick={() => onPanStep(0, -110)}
            aria-label="Mover cámara arriba"
            className="engine-btn rounded p-1.5 cursor-pointer min-h-[34px] min-w-[34px] sm:min-h-[36px] sm:min-w-[36px] flex items-center justify-center"
          >
            <ArrowUp className="w-4 h-4" />
          </button>
          <div />
          <button
            type="button"
            onClick={() => onPanStep(-110, 0)}
            aria-label="Mover cámara izquierda"
            className="engine-btn rounded p-1.5 cursor-pointer min-h-[34px] min-w-[34px] sm:min-h-[36px] sm:min-w-[36px] flex items-center justify-center"
          >
            <ArrowLeft className="w-4 h-4" />
          </button>
          <button
            type="button"
            onClick={() => onPanStep(0, 110)}
            aria-label="Mover cámara abajo"
            className="engine-btn rounded p-1.5 cursor-pointer min-h-[34px] min-w-[34px] sm:min-h-[36px] sm:min-w-[36px] flex items-center justify-center"
          >
            <ArrowDown className="w-4 h-4" />
          </button>
          <button
            type="button"
            onClick={() => onPanStep(110, 0)}
            aria-label="Mover cámara derecha"
            className="engine-btn rounded p-1.5 cursor-pointer min-h-[34px] min-w-[34px] sm:min-h-[36px] sm:min-w-[36px] flex items-center justify-center"
          >
            <ArrowRight className="w-4 h-4" />
          </button>
        </div>
      </div>
    </div>
  );
}
