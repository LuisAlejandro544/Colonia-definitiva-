// GameHud.tsx — Contenedor perimetral modular del HUD para colonia autónoma estilo RimWorld.
// Compone la barra superior interactiva, insignia de arrastre vivo, inspectores cerrables (colono, taller, cultivo y manual de objetos), barra compacta por categorías y cruceta opcional.

import {
  ColonyHudSnapshot,
  CraftRecipeCode,
  CropKindCode,
  DragSelectionSummary,
  ZoneBrushMode,
} from '../engine/gameState';
import { BrushToolbar } from './hud/BrushToolbar';
import { CameraDpad } from './hud/CameraDpad';
import { CarpenterInspector } from './hud/CarpenterInspector';
import { ColonistInspector } from './hud/ColonistInspector';
import { FarmInspector } from './hud/FarmInspector';
import { HudTopBar } from './hud/HudTopBar';
import { ObjectManualInspector } from './hud/ObjectManualInspector';

interface GameHudProps {
  hud: ColonyHudSnapshot;
  speed: 1 | 2;
  muted: boolean;
  showDpad: boolean;
  zoneBrush: ZoneBrushMode;
  selectedCrop: CropKindCode;
  dragSummary: DragSelectionSummary | null;
  onChangeZoneBrush: (mode: ZoneBrushMode) => void;
  onChangeSelectedCrop: (crop: CropKindCode) => void;
  onSelectFarmCrop: (tileIdx: number, crop: CropKindCode) => void;
  onSetBenchRecipe: (benchId: number, recipeCode: CraftRecipeCode) => void;
  onQueueBenchOrder: (benchId: number, delta: number) => void;
  onToggleBenchAuto: (benchId: number) => void;
  onRotateBench: (benchId: number) => void;
  onRotatePreview: () => void;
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

/** Ensambla el HUD perimetral completo sobre el lienzo sin bloquear la observación ni saturar pantallas táctiles. */
export function GameHud({
  hud,
  speed,
  muted,
  showDpad,
  zoneBrush,
  selectedCrop,
  dragSummary,
  onChangeZoneBrush,
  onChangeSelectedCrop,
  onSelectFarmCrop,
  onSetBenchRecipe,
  onQueueBenchOrder,
  onToggleBenchAuto,
  onRotateBench,
  onRotatePreview,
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
    <div className="fixed inset-0 z-20 pointer-events-none flex flex-col justify-between p-1.5 sm:p-3">
      {/* FILA SUPERIOR: Barra de recursos clicable (izquierda) + Herramientas del motor (derecha) */}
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

      {/* Indicador vivo durante el arrastre estilo RimWorld */}
      {dragSummary && dragSummary.tileCount > 0 && (
        <div className="flex justify-center pointer-events-none">
          <div
            data-testid="drag-preview-badge"
            className="engine-panel border-[#e5b869] rounded-lg px-3 py-1 flex items-center gap-2 text-xs font-mono-num text-[#f4eedc] shadow-lg"
          >
            <span className="font-bold text-[#e5b869]">{dragSummary.label}</span>
            <span>
              {dragSummary.shape === 'rect'
                ? `${dragSummary.width}×${dragSummary.height} (${dragSummary.tileCount} losetas)`
                : `${dragSummary.tileCount} loseta${dragSummary.tileCount === 1 ? '' : 's'}`}
            </span>
            {dragSummary.costSummary && (
              <span className="text-[#8bc27a] font-semibold">· {dragSummary.costSummary}</span>
            )}
          </div>
        </div>
      )}

      {/* FILA INFERIOR: Inspectores cerrables + Barra por pestañas (izq) y Cruceta opcional (der) */}
      <div className="flex items-end justify-between gap-1.5 sm:gap-2">
        <div
          className={`engine-panel rounded-lg px-2 sm:px-3 py-1.5 sm:py-2 flex flex-col gap-1.5 pointer-events-auto ${
            showDpad ? 'max-w-[calc(100vw-130px)] sm:max-w-[calc(100vw-150px)]' : 'max-w-[calc(100vw-12px)] sm:max-w-[calc(100vw-24px)]'
          }`}
        >
          {(hud.selected || hud.selectedBench || hud.selectedFarm || hud.selectedObject) && (
            <div className="flex flex-col gap-1.5 max-h-[calc(100dvh-172px)] overflow-y-auto pr-0.5">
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
                  storedStone={hud.stone}
                  storedBricks={hud.stoneBricks}
                  storedCoal={hud.coal}
                  onSetBenchRecipe={onSetBenchRecipe}
                  onQueueBenchOrder={onQueueBenchOrder}
                  onToggleBenchAuto={onToggleBenchAuto}
                  onRotateBench={onRotateBench}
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

              {hud.selectedObject && (
                <ObjectManualInspector
                  object={hud.selectedObject}
                  onCloseInspector={onCloseInspector}
                />
              )}
            </div>
          )}

          <BrushToolbar
            zoneBrush={zoneBrush}
            selectedCrop={selectedCrop}
            benchRotation={hud.benchPlacementRotation}
            potatoSeeds={hud.potatoSeeds}
            carrotSeeds={hud.carrotSeeds}
            treeSaplings={hud.treeSaplings}
            onChangeZoneBrush={onChangeZoneBrush}
            onChangeSelectedCrop={onChangeSelectedCrop}
            onRotatePreview={onRotatePreview}
            onRandomStorageZone={onRandomStorageZone}
          />
        </div>

        {showDpad && <CameraDpad onPanStep={onPanStep} />}
      </div>
    </div>
  );
}
