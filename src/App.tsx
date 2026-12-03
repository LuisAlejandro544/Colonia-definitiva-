/**
 * @license
 * SPDX-License-Identifier: Apache-2.0
 */

// App.tsx — Orquestador principal del juego Silt & Raíz.
// Conecta el bucle 60 FPS en Rust 1.100.1 WASM + Lua 5.5.1 con la configuración de colonia,
// zonas de almacenamiento y observación autónoma sin control directo de los colonos.

import { RotateCw } from 'lucide-react';
import { useCallback, useEffect, useRef, useState } from 'react';
import { AtlasModal } from './components/AtlasModal';
import { ColonySetupModal } from './components/ColonySetupModal';
import { GameHud } from './components/GameHud';
import { LoadingScreen } from './components/LoadingScreen';
import { LuaEditorModal } from './components/LuaEditorModal';
import { PauseModal } from './components/PauseModal';
import { TitleScreen } from './components/TitleScreen';
import { gameAudio } from './engine/audio';
import {
  ColonyHudSnapshot,
  CropKindCode,
  GameScreenState,
  MapSizeCode,
  ZoneBrushMode,
  clientToFramebufferCoords,
  computeInternalResolution,
  createInitialHudSnapshot,
  generateCryptoRandomSeed,
  isPortraitWarningNeeded,
  pickRandomColonyName,
  requestLandscapeFullscreen,
} from './engine/gameState';
import { bootColonyEngine, parseHudSnapshot } from './engine/wasmBridge';
import type { ColonyEngine } from './wasm-pkg/silt_raiz_engine.js';

export default function App() {
  const [screen, setScreen] = useState<GameScreenState>('loading');
  const [loadProgress, setLoadProgress] = useState(8);
  const [loadLabel, setLoadLabel] = useState('Preparando módulo WebAssembly...');
  const [loadError, setLoadError] = useState<string | null>(null);
  const [bootAttempt, setBootAttempt] = useState(0);

  const [rustVersion, setRustVersion] = useState('Rust 1.100.1');
  const [luaVersion, setLuaVersion] = useState('Lua 5.5.1');
  const [speed, setSpeed] = useState<1 | 2>(1);
  const [muted, setMuted] = useState(false);
  const [zoneBrush, setZoneBrush] = useState<ZoneBrushMode>('inspect');
  const [selectedCrop, setSelectedCrop] = useState<CropKindCode>(0);
  const [activeModal, setActiveModal] = useState<'none' | 'atlas' | 'lua' | 'setup'>('none');
  const [portraitHint, setPortraitHint] = useState(false);
  const [portraitStatusMsg, setPortraitStatusMsg] = useState<string | null>(null);

  const [hud, setHud] = useState<ColonyHudSnapshot>(createInitialHudSnapshot);

  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const ctx2dRef = useRef<CanvasRenderingContext2D | null>(null);
  const engineRef = useRef<ColonyEngine | null>(null);
  const imgDataRef = useRef<ImageData | null>(null);
  const fbSizeRef = useRef<{ width: number; height: number }>({ width: 640, height: 360 });
  const refugePosRef = useRef<{ x: number; y: number }>({ x: 1408, y: 1408 });

  const screenRef = useRef<GameScreenState>(screen);
  const speedRef = useRef<1 | 2>(speed);
  const modalRef = useRef(activeModal);
  const brushRef = useRef<ZoneBrushMode>(zoneBrush);
  const selectedCropRef = useRef<CropKindCode>(selectedCrop);
  const needsStaticRenderRef = useRef<boolean>(true);
  const keysRef = useRef<Set<string>>(new Set());
  const dragRef = useRef<{
    active: boolean;
    moved: boolean;
    startX: number;
    startY: number;
    lastX: number;
    lastY: number;
  }>({ active: false, moved: false, startX: 0, startY: 0, lastX: 0, lastY: 0 });

  screenRef.current = screen;
  speedRef.current = speed;
  modalRef.current = activeModal;
  brushRef.current = zoneBrush;
  selectedCropRef.current = selectedCrop;

  useEffect(() => {
    document.body.dataset.state = screen;
  }, [screen]);

  const syncHudNow = useCallback(() => {
    const eng = engineRef.current;
    if (!eng) return;
    setHud(parseHudSnapshot(eng));
  }, []);

  const launchNewColony = useCallback((colonyName: string, sizeCode: MapSizeCode) => {
    if (document.activeElement instanceof HTMLElement) {
      document.activeElement.blur();
    }
    keysRef.current.clear();
    const randomSeed = generateCryptoRandomSeed();
    const eng = engineRef.current;
    if (eng) {
      eng.setup_colony(randomSeed, sizeCode, colonyName);
      const snap = parseHudSnapshot(eng);
      refugePosRef.current = { x: snap.refugeX, y: snap.refugeY };
      eng.set_camera(snap.refugeX, snap.refugeY);
      setHud(snap);
    }
    gameAudio.playStart();
    setZoneBrush('inspect');
    setActiveModal('none');
    setScreen('playing');
  }, []);

  // Arranque inicial del motor Rust WASM + Lua 5.5.1 con semilla aleatoria no fija
  useEffect(() => {
    let cancelled = false;
    const initEngine = async () => {
      try {
        setLoadError(null);
        const { width, height } = computeInternalResolution(window.innerWidth, window.innerHeight);
        fbSizeRef.current = { width, height };
        if (canvasRef.current) {
          canvasRef.current.width = width;
          canvasRef.current.height = height;
        }

        const initialRandomSeed = generateCryptoRandomSeed();
        const bundle = await bootColonyEngine(initialRandomSeed, width, height, (info) => {
          if (!cancelled) {
            setLoadProgress(info.progress);
            setLoadLabel(info.label);
          }
        });
        if (cancelled) {
          bundle.engine.free();
          return;
        }

        engineRef.current = bundle.engine;
        setRustVersion(bundle.rustVersion);
        setLuaVersion(bundle.luaVersion);

        const params = new URLSearchParams(window.location.search);
        if (params.get('autostart') === '1') {
          bundle.engine.setup_colony(generateCryptoRandomSeed(), 1, pickRandomColonyName());
          const snap = parseHudSnapshot(bundle.engine);
          refugePosRef.current = { x: snap.refugeX, y: snap.refugeY };
          setHud(snap);
          setScreen('playing');
        } else {
          const snap = parseHudSnapshot(bundle.engine);
          refugePosRef.current = { x: snap.refugeX, y: snap.refugeY };
          setHud(snap);
          setScreen('title');
        }
      } catch (err) {
        if (!cancelled) {
          setLoadError(
            err instanceof Error
              ? `No se pudo inicializar WebAssembly: ${err.message}`
              : 'Error al iniciar el motor WebAssembly'
          );
        }
      }
    };

    initEngine();
    return () => {
      cancelled = true;
      if (engineRef.current) {
        engineRef.current.free();
        engineRef.current = null;
      }
    };
  }, [bootAttempt]);

  // Ajuste de resolución interna ante cambios de tamaño
  useEffect(() => {
    const updateBounds = () => {
      const vw = window.innerWidth;
      const vh = window.innerHeight;
      const needsPortrait = isPortraitWarningNeeded(vw, vh);
      setPortraitHint(needsPortrait);
      if (!needsPortrait) {
        setPortraitStatusMsg(null);
      }
      const next = computeInternalResolution(vw, vh);
      fbSizeRef.current = next;
      if (canvasRef.current) {
        canvasRef.current.width = next.width;
        canvasRef.current.height = next.height;
      }
      imgDataRef.current = null;
      needsStaticRenderRef.current = true;
      engineRef.current?.resize(next.width, next.height);
    };

    updateBounds();
    window.addEventListener('resize', updateBounds);
    return () => window.removeEventListener('resize', updateBounds);
  }, []);

  // Bucle principal de simulación autónoma y renderizado pixel art a 60 FPS (ahorra CPU cuando está pausado)
  useEffect(() => {
    let rafId = 0;
    let lastTime = performance.now();
    let hudTimer = 0;
    let titleOrbit = 0;

    const frame = (now: number) => {
      const rawDt = (now - lastTime) / 1000;
      lastTime = now;
      const dt = Math.min(Math.max(rawDt, 0.001), 0.05);

      const eng = engineRef.current;
      const canvas = canvasRef.current;
      if (eng && canvas) {
        const st = screenRef.current;
        const modalOpen = modalRef.current !== 'none';
        const isRunning = (st === 'title' || st === 'playing') && !modalOpen;

        if (st === 'title' && !modalOpen) {
          titleOrbit += dt * 0.25;
          eng.step(dt);
          eng.set_camera(
            refugePosRef.current.x + Math.cos(titleOrbit) * 160,
            refugePosRef.current.y + Math.sin(titleOrbit * 0.7) * 95
          );
          needsStaticRenderRef.current = true;
        } else if (st === 'playing' && !modalOpen) {
          const keys = keysRef.current;
          const panSpeed = 320 * dt;
          let pdx = 0;
          let pdy = 0;
          if (keys.has('KeyA') || keys.has('ArrowLeft')) pdx -= panSpeed;
          if (keys.has('KeyD') || keys.has('ArrowRight')) pdx += panSpeed;
          if (keys.has('KeyW') || keys.has('ArrowUp')) pdy -= panSpeed;
          if (keys.has('KeyS') || keys.has('ArrowDown')) pdy += panSpeed;
          if (pdx !== 0 || pdy !== 0) {
            eng.pan_camera(pdx, pdy);
          }

          eng.step(dt * speedRef.current);
          needsStaticRenderRef.current = true;
        }

        if (isRunning || needsStaticRenderRef.current) {
          if (!ctx2dRef.current) {
            ctx2dRef.current = canvas.getContext('2d', { alpha: false });
          }
          const ctx = ctx2dRef.current;
          if (ctx) {
            const rgbaView = eng.render_frame();
            const { width, height } = fbSizeRef.current;
            if (
              !imgDataRef.current ||
              imgDataRef.current.width !== width ||
              imgDataRef.current.height !== height
            ) {
              imgDataRef.current = ctx.createImageData(width, height);
            }
            if (rgbaView.length === width * height * 4) {
              imgDataRef.current.data.set(rgbaView);
              ctx.imageSmoothingEnabled = false;
              ctx.putImageData(imgDataRef.current, 0, 0);
            }
          }
          needsStaticRenderRef.current = false;
        }

        hudTimer += dt;
        if (hudTimer >= 0.16 && st === 'playing' && !modalOpen) {
          hudTimer = 0;
          setHud(parseHudSnapshot(eng));
        }
      }

      rafId = requestAnimationFrame(frame);
    };

    rafId = requestAnimationFrame(frame);
    return () => cancelAnimationFrame(rafId);
  }, []);

  // Teclado global
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) {
        return;
      }
      if (screenRef.current === 'title' && modalRef.current === 'none') {
        if (e.code === 'Enter' || e.code === 'Space') {
          e.preventDefault();
          setActiveModal('setup');
          return;
        }
      }

      if (e.code === 'Escape' || e.code === 'KeyP') {
        if (modalRef.current !== 'none') {
          setActiveModal('none');
          return;
        }
        if (screenRef.current === 'playing') {
          setScreen('paused');
          syncHudNow();
          return;
        }
        if (screenRef.current === 'paused') {
          setScreen('playing');
          return;
        }
      }

      if (e.code === 'KeyM' && modalRef.current === 'none') {
        gameAudio.muted = !gameAudio.muted;
        setMuted(gameAudio.muted);
      }

      keysRef.current.add(e.code);
    };

    const onKeyUp = (e: KeyboardEvent) => {
      keysRef.current.delete(e.code);
    };

    const clearInputs = () => {
      keysRef.current.clear();
      dragRef.current.active = false;
    };

    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
    window.addEventListener('blur', clearInputs);
    document.addEventListener('visibilitychange', clearInputs);

    return () => {
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
      window.removeEventListener('blur', clearInputs);
      document.removeEventListener('visibilitychange', clearInputs);
    };
  }, [syncHudNow]);

  const applyBrushAtClient = (clientX: number, clientY: number, mode: ZoneBrushMode): boolean => {
    if (!engineRef.current || !canvasRef.current) return false;
    const rect = canvasRef.current.getBoundingClientRect();
    const { sx, sy } = clientToFramebufferCoords(
      clientX,
      clientY,
      rect,
      fbSizeRef.current.width,
      fbSizeRef.current.height
    );
    let changed = false;
    if (mode === 'add_zone') {
      changed = engineRef.current.set_storage_zone_screen(sx, sy, true);
    } else if (mode === 'remove_zone') {
      changed = engineRef.current.set_storage_zone_screen(sx, sy, false);
    } else if (mode === 'designate_chop') {
      changed = engineRef.current.designate_work_screen(sx, sy, 1);
    } else if (mode === 'designate_mine') {
      changed = engineRef.current.designate_work_screen(sx, sy, 2);
    } else if (mode === 'designate_cut') {
      changed = engineRef.current.designate_work_screen(sx, sy, 3);
    } else if (mode === 'build_wall') {
      changed = engineRef.current.designate_wall_screen(sx, sy);
    } else if (mode === 'add_farm') {
      changed = engineRef.current.set_farm_zone_screen(sx, sy, selectedCropRef.current);
    }
    if (changed) {
      needsStaticRenderRef.current = true;
      syncHudNow();
    }
    return changed;
  };

  // Interacción en el lienzo: pintar zonas, designar tala/minado, mover cámara o inspeccionar
  const handlePointerDown = (e: React.PointerEvent<HTMLCanvasElement>) => {
    if (screen !== 'playing' || activeModal !== 'none') return;
    e.currentTarget.setPointerCapture(e.pointerId);
    dragRef.current = {
      active: true,
      moved: false,
      startX: e.clientX,
      startY: e.clientY,
      lastX: e.clientX,
      lastY: e.clientY,
    };

    const mode = brushRef.current;
    if (mode !== 'inspect') {
      const changed = applyBrushAtClient(e.clientX, e.clientY, mode);
      if (changed) {
        if (mode === 'remove_zone') gameAudio.playClick();
        else gameAudio.playAssign();
      }
    }
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLCanvasElement>) => {
    if (!dragRef.current.active || screen !== 'playing') return;
    const mode = brushRef.current;
    if (mode !== 'inspect') {
      applyBrushAtClient(e.clientX, e.clientY, mode);
      return;
    }

    const dx = e.clientX - dragRef.current.lastX;
    const dy = e.clientY - dragRef.current.lastY;
    const totalDist = Math.hypot(e.clientX - dragRef.current.startX, e.clientY - dragRef.current.startY);
    if (totalDist > 6) {
      dragRef.current.moved = true;
    }
    dragRef.current.lastX = e.clientX;
    dragRef.current.lastY = e.clientY;

    if (dragRef.current.moved && engineRef.current && canvasRef.current) {
      const rect = canvasRef.current.getBoundingClientRect();
      const scaleX = fbSizeRef.current.width / Math.max(1, rect.width);
      const scaleY = fbSizeRef.current.height / Math.max(1, rect.height);
      engineRef.current.pan_camera(-dx * scaleX, -dy * scaleY);
    }
  };

  const handlePointerUp = (e: React.PointerEvent<HTMLCanvasElement>) => {
    if (!dragRef.current.active) return;
    const wasMoved = dragRef.current.moved;
    dragRef.current.active = false;
    if (
      brushRef.current === 'inspect' &&
      !wasMoved &&
      screen === 'playing' &&
      engineRef.current &&
      canvasRef.current
    ) {
      const rect = canvasRef.current.getBoundingClientRect();
      const { sx, sy } = clientToFramebufferCoords(
        e.clientX,
        e.clientY,
        rect,
        fbSizeRef.current.width,
        fbSizeRef.current.height
      );
      engineRef.current.click_screen(sx, sy);
      gameAudio.playClick();
      syncHudNow();
    }
  };

  const handleWheel = (e: React.WheelEvent<HTMLCanvasElement>) => {
    if (screen !== 'playing' || !engineRef.current) return;
    const cur = engineRef.current.get_zoom();
    const delta = e.deltaY > 0 ? -0.15 : 0.15;
    engineRef.current.set_zoom(cur + delta);
    syncHudNow();
  };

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

  return (
    <div className="relative w-full h-full overflow-hidden bg-[#0e1111]">
      <canvas
        ref={canvasRef}
        data-testid="colony-canvas"
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onWheel={handleWheel}
        className={`w-full h-full block pixel-canvas ${
          zoneBrush === 'inspect' ? 'cursor-grab active:cursor-grabbing' : 'cursor-cell'
        }`}
      />

      {screen === 'loading' && (
        <LoadingScreen
          progress={loadProgress}
          label={loadLabel}
          error={loadError}
          onRetry={() => setBootAttempt((n) => n + 1)}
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
          zoneBrush={zoneBrush}
          selectedCrop={selectedCrop}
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
          mapSizeLabel={hud.mapSizeLabel}
          seed={hud.seed}
          cycle={hud.cycle}
          wood={hud.wood}
          stone={hud.stone}
          food={hud.food}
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
        />
      )}

      {activeModal === 'setup' && (
        <ColonySetupModal
          initialSize={hud.mapSizeCode}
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

      {/* Aviso interactivo en móvil vertical: al tocarlo activa pantalla completa y horizontal automático */}
      {portraitHint && activeModal === 'none' && (
        <button
          type="button"
          data-testid="portrait-fullscreen-btn"
          onClick={async () => {
            gameAudio.playClick();
            const res = await requestLandscapeFullscreen();
            if (res.fullscreenRequested && res.orientationLocked) {
              setPortraitHint(false);
              setPortraitStatusMsg(null);
            } else if (res.fullscreenRequested) {
              setPortraitStatusMsg('Pantalla completa activa · Gira el teléfono a horizontal');
            } else {
              setPortraitStatusMsg('Gira el teléfono a horizontal y activa pantalla completa');
            }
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
