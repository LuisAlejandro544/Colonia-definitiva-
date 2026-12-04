/**
 * @license
 * SPDX-License-Identifier: Apache-2.0
 */

// App.tsx — Orquestador modular principal del juego Silt & Raíz.
// Compone los hooks de ciclo de vida WASM, bucle 60 FPS y controles del lienzo junto a pantallas y modales.

import { RotateCw } from 'lucide-react';
import { useCallback, useState } from 'react';
import { AtlasModal } from './components/AtlasModal';
import { ColonySetupModal } from './components/ColonySetupModal';
import { FocusTreeModal } from './components/FocusTreeModal';
import { GameHud } from './components/GameHud';
import { LoadingScreen } from './components/LoadingScreen';
import { LuaEditorModal } from './components/LuaEditorModal';
import { PauseModal } from './components/PauseModal';
import { TitleScreen } from './components/TitleScreen';
import { gameAudio } from './engine/audio';
import {
  BiomeGuideCode,
  CropKindCode,
  MapSizeCode,
  ZoneBrushMode,
  nextBenchRotation,
} from './engine/gameState';
import { useCanvasControls } from './hooks/useCanvasControls';
import { useColonyEngine } from './hooks/useColonyEngine';
import { ActiveModalKind, useGameLoop } from './hooks/useGameLoop';

/** Componente raíz que coordina pantallas, modales y el enlace con el motor Rust WASM + Lua 5.5.1. */
export default function App() {
  const [speed, setSpeed] = useState<1 | 2>(1);
  const [muted, setMuted] = useState(false);
  const [zoneBrush, setZoneBrush] = useState<ZoneBrushMode>('inspect');
  const [selectedCrop, setSelectedCrop] = useState<CropKindCode>(0);
  const [activeModal, setActiveModal] = useState<ActiveModalKind>('none');
  const [showDpad, setShowDpad] = useState<boolean>(() => {
    if (typeof window !== 'undefined' && typeof window.matchMedia === 'function') {
      return !window.matchMedia('(pointer: coarse)').matches;
    }
    return true;
  });

  const {
    screen,
    setScreen,
    loadProgress,
    loadLabel,
    loadError,
    retryBoot,
    rustVersion,
    luaVersion,
    portraitHint,
    portraitStatusMsg,
    handlePortraitFullscreen,
    hud,
    setHud,
    syncHudNow,
    setupColonyWorld,
    getWorldPreviewPng,
    exportColonySavePayload,
    importColonySavePayload,
    canvasRef,
    ctx2dRef,
    webgpuRef,
    rendererKindRef,
    engineRef,
    imgDataRef,
    fbSizeRef,
    refugePosRef,
    needsStaticRenderRef,
    screenRef,
  } = useColonyEngine();

  const {
    dragSummary,
    clearDrag,
    handlePointerDown,
    handlePointerMove,
    handlePointerUp,
    handlePointerCancel,
    handleWheel,
  } = useCanvasControls({
    engineRef,
    canvasRef,
    fbSizeRef,
    needsStaticRenderRef,
    screen,
    activeModal,
    zoneBrush,
    selectedCrop,
    gridW: hud.gridW,
    gridH: hud.gridH,
    syncHudNow,
  });

  const handleRotatePreview = useCallback(() => {
    const eng = engineRef.current;
    if (!eng) return;
    const next = nextBenchRotation(eng.get_bench_rotation_preview());
    eng.set_bench_rotation_preview(next);
    gameAudio.playClick();
    needsStaticRenderRef.current = true;
    syncHudNow();
  }, [engineRef, needsStaticRenderRef, syncHudNow]);

  const handleRotateBench = useCallback(
    (benchId: number) => {
      if (engineRef.current?.rotate_bench(benchId)) {
        gameAudio.playClick();
        needsStaticRenderRef.current = true;
        syncHudNow();
      }
    },
    [engineRef, needsStaticRenderRef, syncHudNow]
  );

  const handleRotateKey = useCallback(() => {
    if (hud.selectedBench) {
      handleRotateBench(hud.selectedBench.id);
    } else if (zoneBrush === 'build_bench' || zoneBrush === 'build_mason_bench') {
      handleRotatePreview();
    }
  }, [handleRotateBench, handleRotatePreview, hud.selectedBench, zoneBrush]);

  const { clearKeys } = useGameLoop({
    engineRef,
    canvasRef,
    ctx2dRef,
    webgpuRef,
    rendererKindRef,
    imgDataRef,
    fbSizeRef,
    refugePosRef,
    needsStaticRenderRef,
    screenRef,
    speed,
    activeModal,
    setScreen,
    setActiveModal,
    setMuted,
    setHud,
    syncHudNow,
    onClearDrag: clearDrag,
    onRotateKey: handleRotateKey,
  });

  const launchNewColony = useCallback(
    (
      colonyName: string,
      sizeCode: MapSizeCode,
      biomeGuide: BiomeGuideCode = 0,
      customSeed?: number
    ) => {
      if (document.activeElement instanceof HTMLElement) {
        document.activeElement.blur();
      }
      clearKeys();
      setupColonyWorld(colonyName, sizeCode, biomeGuide, customSeed);
      gameAudio.playStart();
      setZoneBrush('inspect');
      setActiveModal('none');
      setScreen('playing');
    },
    [clearKeys, setScreen, setupColonyWorld]
  );

  const handleCycleColonist = () => {
    if (!engineRef.current) return;
    const curId = hud.selected?.id ?? 0;
    const nextId = (curId % hud.colonists) + 1;
    engineRef.current.select_colonist(nextId);
    gameAudio.playClick();
    syncHudNow();
  };

  const handleRandomStorageZone = () => {
    if (!engineRef.current) return;
    if (engineRef.current.place_random_storage_zone()) {
      gameAudio.playAssign();
      syncHudNow();
    }
  };

  const handleLoadSavedColony = useCallback(
    (payload: string): boolean => {
      if (!importColonySavePayload(payload)) return false;
      clearKeys();
      gameAudio.playStart();
      setZoneBrush('inspect');
      setActiveModal('none');
      setScreen('playing');
      return true;
    },
    [clearKeys, importColonySavePayload, setScreen]
  );

  return (
    <div className="relative w-full h-full overflow-hidden bg-[#0e1111]">
      <canvas
        ref={canvasRef}
        data-testid="colony-canvas"
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onPointerCancel={handlePointerCancel}
        onContextMenu={(e) => e.preventDefault()}
        onWheel={handleWheel}
        className={`w-full h-full block pixel-canvas touch-none ${
          zoneBrush === 'inspect' ? 'cursor-grab active:cursor-grabbing' : 'cursor-cell'
        }`}
      />

      {screen === 'loading' && (
        <LoadingScreen
          progress={loadProgress}
          label={loadLabel}
          error={loadError}
          onRetry={retryBoot}
        />
      )}

      {screen === 'title' && (
        <TitleScreen
          rustVersion={rustVersion}
          luaVersion={luaVersion}
          onStartSetup={() => {
            gameAudio.playClick();
            setActiveModal('setup');
          }}
          onLoadSavedColony={handleLoadSavedColony}
          onOpenAtlas={() => {
            gameAudio.playClick();
            setActiveModal('atlas');
          }}
          onOpenLua={() => {
            gameAudio.playClick();
            setActiveModal('lua');
          }}
        />
      )}

      {screen === 'playing' && (
        <GameHud
          hud={hud}
          speed={speed}
          muted={muted}
          showDpad={showDpad}
          zoneBrush={zoneBrush}
          selectedCrop={selectedCrop}
          dragSummary={dragSummary}
          onChangeZoneBrush={(m) => {
            gameAudio.playClick();
            setZoneBrush(m);
          }}
          onChangeSelectedCrop={(crop) => {
            gameAudio.playClick();
            setSelectedCrop(crop);
          }}
          onSelectFarmCrop={(tileIdx, crop) => {
            if (engineRef.current?.set_farm_zone_crop(tileIdx, crop, true)) {
              gameAudio.playAssign();
              needsStaticRenderRef.current = true;
              syncHudNow();
            }
          }}
          onSetBenchRecipe={(benchId, recipeCode) => {
            if (engineRef.current?.set_bench_recipe(benchId, recipeCode)) {
              gameAudio.playClick();
              needsStaticRenderRef.current = true;
              syncHudNow();
            }
          }}
          onQueueBenchOrder={(benchId, delta) => {
            if (engineRef.current?.queue_bench_order(benchId, delta)) {
              gameAudio.playAssign();
              syncHudNow();
            }
          }}
          onToggleBenchAuto={(benchId) => {
            if (engineRef.current?.toggle_bench_auto(benchId)) {
              gameAudio.playClick();
              syncHudNow();
            }
          }}
          onRotateBench={handleRotateBench}
          onRotatePreview={handleRotatePreview}
          onRandomStorageZone={handleRandomStorageZone}
          onCloseInspector={() => {
            engineRef.current?.clear_selection();
            gameAudio.playClick();
            syncHudNow();
          }}
          onToggleProfession={(colonistId, profCode) => {
            if (engineRef.current?.toggle_colonist_profession(colonistId, profCode)) {
              gameAudio.playClick();
              syncHudNow();
            }
          }}
          onToggleSpeed={() => {
            gameAudio.playClick();
            setSpeed((s) => (s === 1 ? 2 : 1));
          }}
          onZoomDelta={(delta) => {
            if (!engineRef.current) return;
            engineRef.current.set_zoom(engineRef.current.get_zoom() + delta);
            needsStaticRenderRef.current = true;
            syncHudNow();
          }}
          onPanStep={(dx, dy) => {
            engineRef.current?.pan_camera(dx, dy);
            needsStaticRenderRef.current = true;
          }}
          onCycleColonist={handleCycleColonist}
          onSelectLeader={() => {
            if (!engineRef.current || hud.leader.id <= 0) return;
            engineRef.current.select_colonist(hud.leader.id);
            gameAudio.playClick();
            needsStaticRenderRef.current = true;
            syncHudNow();
          }}
          onOpenFocus={() => {
            gameAudio.playClick();
            syncHudNow();
            setActiveModal('focus');
          }}
          onOpenAtlas={() => {
            gameAudio.playClick();
            setActiveModal('atlas');
          }}
          onOpenLua={() => {
            gameAudio.playClick();
            setActiveModal('lua');
          }}
          onToggleMute={() => {
            gameAudio.muted = !gameAudio.muted;
            setMuted(gameAudio.muted);
          }}
          onPause={() => {
            gameAudio.playClick();
            syncHudNow();
            setScreen('paused');
          }}
        />
      )}

      {screen === 'paused' && activeModal === 'none' && (
        <PauseModal
          colonyName={hud.colonyName}
          biomeName={hud.biomeName}
          mapSizeLabel={hud.mapSizeLabel}
          seed={hud.seed}
          cycle={hud.cycle}
          colonists={hud.colonists}
          wood={hud.wood}
          stone={hud.stone}
          food={hud.food}
          showDpad={showDpad}
          onToggleDpad={() => {
            gameAudio.playClick();
            setShowDpad((v) => !v);
          }}
          onResume={() => {
            gameAudio.playClick();
            setScreen('playing');
          }}
          onNewColony={() => {
            gameAudio.playClick();
            setActiveModal('setup');
          }}
          onOpenAtlas={() => {
            gameAudio.playClick();
            setActiveModal('atlas');
          }}
          onBackToTitle={() => {
            gameAudio.playClick();
            setScreen('title');
          }}
          onExportSaveData={exportColonySavePayload}
          onLoadSaveData={handleLoadSavedColony}
        />
      )}

      {activeModal === 'setup' && (
        <ColonySetupModal
          initialSize={hud.mapSizeCode}
          getPreviewPng={getWorldPreviewPng}
          onConfirm={launchNewColony}
          onCancel={() => setActiveModal('none')}
        />
      )}

      {activeModal === 'atlas' && engineRef.current && (
        <AtlasModal
          seed={hud.seed}
          getAtlasPng={() => engineRef.current!.export_atlas_png()}
          getWorldPng={() => engineRef.current!.export_world_png()}
          onClose={() => setActiveModal('none')}
        />
      )}

      {activeModal === 'lua' && engineRef.current && (
        <LuaEditorModal
          luaVersion={luaVersion}
          initialSource={engineRef.current.get_lua_source()}
          logs={hud.luaLogs}
          runtimeError={hud.luaError}
          onApplyScript={(src) => {
            const res = engineRef.current!.eval_lua(src);
            syncHudNow();
            return res;
          }}
          onClose={() => setActiveModal('none')}
        />
      )}

      {activeModal === 'focus' && engineRef.current && (
        <FocusTreeModal
          leader={hud.leader}
          focusTree={hud.focusTree}
          onSelectCriterion={(code) => {
            if (engineRef.current?.set_leader_criterion(code)) {
              gameAudio.playAssign();
              needsStaticRenderRef.current = true;
              syncHudNow();
            }
          }}
          onSelectFocusNode={(nodeId) => {
            if (engineRef.current?.set_focus_target(nodeId)) {
              gameAudio.playClick();
              syncHudNow();
            }
          }}
          onToggleAuto={() => {
            engineRef.current?.toggle_focus_auto();
            gameAudio.playClick();
            syncHudNow();
          }}
          onClose={() => setActiveModal('none')}
        />
      )}

      {/* Aviso interactivo en móvil vertical: al tocarlo activa pantalla completa y horizontal automático */}
      {portraitHint && activeModal === 'none' && (
        <button
          type="button"
          data-testid="portrait-fullscreen-btn"
          onClick={() => {
            gameAudio.playClick();
            void handlePortraitFullscreen();
          }}
          className={`fixed left-1/2 -translate-x-1/2 z-30 engine-panel border-[#e5b869] rounded-lg px-3.5 py-2 flex items-center justify-center gap-2 text-xs font-semibold text-[#f3d18a] shadow-lg cursor-pointer pointer-events-auto w-[min(92vw,340px)] text-center hover:bg-[#1f2926] active:scale-[0.98] transition ${
            screen === 'playing' ? 'top-24' : 'top-3'
          }`}
        >
          <RotateCw className="w-4 h-4 shrink-0 text-[#e5b869]" />
          <span>
            {portraitStatusMsg ?? 'Modo vertical · Toca aquí para horizontal y pantalla completa'}
          </span>
        </button>
      )}
    </div>
  );
}
