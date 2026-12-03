// GameHud.tsx — Contenedor perimetral modular del HUD para colonia autónoma estilo RimWorld.
// Compone la barra superior, inspectores cerrables (colono y cultivo), barra de pinceles y cruceta de cámara.

import {
  ColonyHudSnapshot,
  CraftRecipeCode,
  CropKindCode,
  ZoneBrushMode,
} from '../engine/gameState';
import { BrushToolbar } from './hud/BrushToolbar';
import { CameraDpad } from './hud/CameraDpad';
import { CarpenterInspector } from './hud/CarpenterInspector';
import { ColonistInspector } from './hud/ColonistInspector';
import { FarmInspector } from './hud/FarmInspector';
import { HudTopBar } from './hud/HudTopBar';

interface GameHudProps {
  hud: ColonyHudSnapshot;
  speed: 1 | 2;
  muted: boolean;
  zoneBrush: ZoneBrushMode;
  selectedCrop: CropKindCode;
  onChangeZoneBrush: (mode: ZoneBrushMode) => void;
  onChangeSelectedCrop: (crop: CropKindCode) => void;
  onSelectFarmCrop: (tileIdx: number, crop: CropKindCode) => void;
  onSetBenchRecipe: (benchId: number, recipeCode: CraftRecipeCode) => void;
  onQueueBenchOrder: (benchId: number, delta: number) => void;
  onToggleBenchAuto: (benchId: number) => void;
  onRandomStorageZone: () => void;
  onCloseInspector: () => void;
  onToggleProfession: (colonistId: number, profCode: number) => void;
  onToggleSpeed: () => void;
  onZoomDelta: (delta: number) => void;
  onPanStep: (dx: number, dy: number) => void;
  onCycleColonist: () => void;
  onSelectLeader: () => void;
  onOpenFocus: () => void;
  onOpenAtlas: () => void;
  onOpenLua: () => void;
  onToggleMute: () => void;
  onPause: () => void;
}

/** Ensambla el HUD perimetral completo sobre el lienzo sin bloquear la observación autónoma. */
export function GameHud({
  hud,
  speed,
  muted,
  zoneBrush,
  selectedCrop,
  onChangeZoneBrush,
  onChangeSelectedCrop,
  onSelectFarmCrop,
  onSetBenchRecipe,
  onQueueBenchOrder,
  onToggleBenchAuto,
  onRandomStorageZone,
  onCloseInspector,
  onToggleProfession,
  onToggleSpeed,
  onZoomDelta,
  onPanStep,
  onCycleColonist,
  onSelectLeader,
  onOpenFocus,
  onOpenAtlas,
  onOpenLua,
  onToggleMute,
  onPause,
}: GameHudProps) {
  return (
    <div className="fixed inset-0 z-20 pointer-events-none flex flex-col justify-between p-2 sm:p-3.5">
      {/* FILA SUPERIOR: Colonia, Bioma y Almacén (izquierda) + Herramientas del motor (derecha) */}
      <HudTopBar
        hud={hud}
        speed={speed}
        muted={muted}
        onToggleSpeed={onToggleSpeed}
        onZoomDelta={onZoomDelta}
        onSelectLeader={onSelectLeader}
        onOpenFocus={onOpenFocus}
        onOpenAtlas={onOpenAtlas}
        onOpenLua={onOpenLua}
        onToggleMute={onToggleMute}
        onPause={onPause}
      />

      {/* FILA INFERIOR: Inspectores cerrables + Órdenes/Zonas/Construcción/Cultivos (izq) y Cruceta cámara (der) */}
      <div className="flex items-end justify-between gap-1.5 sm:gap-2">
        <div className="engine-panel rounded-lg px-2.5 sm:px-3 py-2 flex flex-col gap-2 pointer-events-auto max-w-[calc(100vw-134px)] sm:max-w-3xl max-h-[calc(100dvh-96px)] overflow-y-auto">
          {hud.selected && (
            <ColonistInspector
              colonist={hud.selected}
              onCycleColonist={onCycleColonist}
              onCloseInspector={onCloseInspector}
              onToggleProfession={onToggleProfession}
            />
          )}

          {hud.selectedBench && (
            <CarpenterInspector
              bench={hud.selectedBench}
              storedWood={hud.wood}
              storedPlanks={hud.planks}
              onSetBenchRecipe={onSetBenchRecipe}
              onQueueBenchOrder={onQueueBenchOrder}
              onToggleBenchAuto={onToggleBenchAuto}
              onCloseInspector={onCloseInspector}
            />
          )}

          {hud.selectedFarm && (
            <FarmInspector
              farm={hud.selectedFarm}
              potatoSeeds={hud.potatoSeeds}
              carrotSeeds={hud.carrotSeeds}
              onSelectFarmCrop={onSelectFarmCrop}
              onCloseInspector={onCloseInspector}
            />
          )}

          <BrushToolbar
            zoneBrush={zoneBrush}
            selectedCrop={selectedCrop}
            potatoSeeds={hud.potatoSeeds}
            carrotSeeds={hud.carrotSeeds}
            onChangeZoneBrush={onChangeZoneBrush}
            onChangeSelectedCrop={onChangeSelectedCrop}
            onRandomStorageZone={onRandomStorageZone}
          />
        </div>

        <CameraDpad onPanStep={onPanStep} />
      </div>
    </div>
  );
}
