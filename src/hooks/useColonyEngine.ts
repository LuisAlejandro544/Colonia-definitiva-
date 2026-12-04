// useColonyEngine.ts — Hook modular que gestiona el arranque del motor Rust WASM + Lua 5.5.1,
// el redimensionado del framebuffer, la orientación horizontal móvil y las instantáneas del HUD.

import { useCallback, useEffect, useRef, useState } from 'react';
import {
  BiomeGuideCode,
  ColonyHudSnapshot,
  GameScreenState,
  MapSizeCode,
  computeInternalResolution,
  createInitialHudSnapshot,
  generateCryptoRandomSeed,
  isPortraitWarningNeeded,
  pickRandomColonyName,
  requestLandscapeFullscreen,
} from '../engine/gameState';
import { bootColonyEngine, parseHudSnapshot, renderWorldPreviewPng } from '../engine/wasmBridge';
import { WebGpuPresenter, createWebGpuPresenter } from '../engine/webgpuRenderer';
import type { ColonyEngine } from '../wasm-pkg/silt_raiz_engine.js';

/** Encapsula la instancia WebAssembly, referencias del canvas y ciclo de vida de carga/redimensionado. */
export function useColonyEngine() {
  const [screen, setScreen] = useState<GameScreenState>('loading');
  const [loadProgress, setLoadProgress] = useState(8);
  const [loadLabel, setLoadLabel] = useState('Preparando módulo WebAssembly...');
  const [loadError, setLoadError] = useState<string | null>(null);
  const [bootAttempt, setBootAttempt] = useState(0);

  const [rustVersion, setRustVersion] = useState('Rust 1.100.1');
  const [luaVersion, setLuaVersion] = useState('Lua 5.5.1');
  const [portraitHint, setPortraitHint] = useState(false);
  const [portraitStatusMsg, setPortraitStatusMsg] = useState<string | null>(null);
  const [hud, setHud] = useState<ColonyHudSnapshot>(createInitialHudSnapshot);

  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const ctx2dRef = useRef<CanvasRenderingContext2D | null>(null);
  const webgpuRef = useRef<WebGpuPresenter | null>(null);
  const rendererKindRef = useRef<'pending' | 'webgpu' | 'canvas2d'>('pending');
  const engineRef = useRef<ColonyEngine | null>(null);
  const imgDataRef = useRef<ImageData | null>(null);
  const fbSizeRef = useRef<{ width: number; height: number }>({ width: 640, height: 360 });
  const refugePosRef = useRef<{ x: number; y: number }>({ x: 1408, y: 1408 });
  const needsStaticRenderRef = useRef<boolean>(true);
  const screenRef = useRef<GameScreenState>(screen);

  screenRef.current = screen;

  useEffect(() => {
    document.body.dataset.state = screen;
  }, [screen]);

  const syncHudNow = useCallback(() => {
    const eng = engineRef.current;
    if (!eng) return;
    setHud(parseHudSnapshot(eng));
  }, []);

  const setupColonyWorld = useCallback(
    (
      colonyName: string,
      sizeCode: MapSizeCode,
      biomeGuide: BiomeGuideCode = 0,
      seedOverride?: number
    ) => {
      const seedToUse =
        typeof seedOverride === 'number' && Number.isFinite(seedOverride) && seedOverride > 0
          ? seedOverride >>> 0
          : generateCryptoRandomSeed();
      const eng = engineRef.current;
      if (eng) {
        eng.setup_colony_guided(seedToUse, sizeCode, biomeGuide, colonyName);
        const snap = parseHudSnapshot(eng);
        refugePosRef.current = { x: snap.refugeX, y: snap.refugeY };
        eng.set_camera(snap.refugeX, snap.refugeY);
        setHud(snap);
        needsStaticRenderRef.current = true;
      }
    },
    []
  );

  const getWorldPreviewPng = useCallback(
    (seed: number, sizeCode: MapSizeCode, biomeGuide: BiomeGuideCode): Uint8Array => {
      const safeSeed = seed >>> 0;
      if (engineRef.current) {
        return engineRef.current.export_preview_png(safeSeed, sizeCode, biomeGuide);
      }
      return renderWorldPreviewPng(safeSeed, sizeCode, biomeGuide);
    },
    []
  );

  const exportColonySavePayload = useCallback((): string | null => {
    const eng = engineRef.current;
    if (!eng) return null;
    const raw = eng.export_save_data();
    return raw && raw.startsWith('SILT_RAIZ_SAVE_V1') ? raw : null;
  }, []);

  const importColonySavePayload = useCallback((raw: string): boolean => {
    const eng = engineRef.current;
    if (!eng || !raw) return false;
    const ok = eng.import_save_data(raw);
    if (!ok) return false;
    const snap = parseHudSnapshot(eng);
    refugePosRef.current = { x: snap.refugeX, y: snap.refugeY };
    setHud(snap);
    needsStaticRenderRef.current = true;
    return true;
  }, []);

  const handlePortraitFullscreen = useCallback(async () => {
    const res = await requestLandscapeFullscreen();
    if (res.fullscreenRequested && res.orientationLocked) {
      setPortraitHint(false);
      setPortraitStatusMsg(null);
    } else if (res.fullscreenRequested) {
      setPortraitStatusMsg('Pantalla completa activa · Gira el teléfono a horizontal');
    } else {
      setPortraitStatusMsg('Gira el teléfono a horizontal y activa pantalla completa');
    }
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

  // Negocia WebGPU primero (sin tocar getContext('2d')) con fallback transparente a Canvas 2D
  useEffect(() => {
    let cancelled = false;
    const canvas = canvasRef.current;
    if (!canvas) {
      rendererKindRef.current = 'canvas2d';
      return;
    }

    rendererKindRef.current = 'pending';
    void createWebGpuPresenter(canvas).then((presenter) => {
      if (cancelled) {
        presenter?.destroy();
        return;
      }
      if (presenter) {
        webgpuRef.current = presenter;
        rendererKindRef.current = 'webgpu';
        canvas.dataset.renderer = 'webgpu';
      } else {
        rendererKindRef.current = 'canvas2d';
        canvas.dataset.renderer = 'canvas2d';
      }
      needsStaticRenderRef.current = true;
    });

    return () => {
      cancelled = true;
      webgpuRef.current?.destroy();
      webgpuRef.current = null;
    };
  }, []);

  // Ajuste de resolución interna ante cambios de tamaño o rotación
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

  return {
    screen,
    setScreen,
    loadProgress,
    loadLabel,
    loadError,
    retryBoot: () => setBootAttempt((n) => n + 1),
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
  };
}
