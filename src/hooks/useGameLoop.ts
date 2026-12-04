// useGameLoop.ts — Bucle de simulación 60 FPS en WASM y atajos globales de teclado.
// Desacopla `requestAnimationFrame` de React, detiene `step`/`render_frame` en pausa
// y sincroniza la instantánea del HUD a ~6 Hz sin bloquear el hilo visual.

import { Dispatch, MutableRefObject, SetStateAction, useEffect, useRef } from 'react';
import { gameAudio } from '../engine/audio';
import type { ColonyHudSnapshot, GameScreenState } from '../engine/gameState';
import { parseHudSnapshot } from '../engine/wasmBridge';
import type { WebGpuPresenter } from '../engine/webgpuRenderer';
import type { ColonyEngine } from '../wasm-pkg/silt_raiz_engine.js';

export type ActiveModalKind = 'none' | 'atlas' | 'lua' | 'setup' | 'focus';

interface UseGameLoopParams {
  engineRef: MutableRefObject<ColonyEngine | null>;
  canvasRef: MutableRefObject<HTMLCanvasElement | null>;
  ctx2dRef: MutableRefObject<CanvasRenderingContext2D | null>;
  webgpuRef: MutableRefObject<WebGpuPresenter | null>;
  rendererKindRef: MutableRefObject<'pending' | 'webgpu' | 'canvas2d'>;
  imgDataRef: MutableRefObject<ImageData | null>;
  fbSizeRef: MutableRefObject<{ width: number; height: number }>;
  refugePosRef: MutableRefObject<{ x: number; y: number }>;
  needsStaticRenderRef: MutableRefObject<boolean>;
  screenRef: MutableRefObject<GameScreenState>;
  speed: 1 | 2;
  activeModal: ActiveModalKind;
  setScreen: Dispatch<SetStateAction<GameScreenState>>;
  setActiveModal: Dispatch<SetStateAction<ActiveModalKind>>;
  setMuted: Dispatch<SetStateAction<boolean>>;
  setHud: Dispatch<SetStateAction<ColonyHudSnapshot>>;
  syncHudNow: () => void;
  onClearDrag: () => void;
  onRotateKey?: () => void;
}

/** Ejecuta el bucle RAF de renderizado/simulación WASM y escucha teclado global. */
export function useGameLoop({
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
  onClearDrag,
  onRotateKey,
}: UseGameLoopParams) {
  const speedRef = useRef<1 | 2>(speed);
  const modalRef = useRef<ActiveModalKind>(activeModal);
  const keysRef = useRef<Set<string>>(new Set());
  const rotateKeyRef = useRef(onRotateKey);

  speedRef.current = speed;
  modalRef.current = activeModal;
  rotateKeyRef.current = onRotateKey;

  // Bucle principal de simulación autónoma y renderizado pixel art a 60 FPS (ahorra CPU en pausa)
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
          const rKind = rendererKindRef.current;
          if (rKind === 'webgpu' && webgpuRef.current) {
            const rgbaView = eng.render_frame();
            const { width, height } = fbSizeRef.current;
            webgpuRef.current.present(rgbaView, width, height);
            canvas.dataset.renderer = 'webgpu';
            needsStaticRenderRef.current = false;
          } else if (rKind === 'canvas2d') {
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
              canvas.dataset.renderer = 'canvas2d';
            }
            needsStaticRenderRef.current = false;
          }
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
  }, [
    canvasRef,
    ctx2dRef,
    webgpuRef,
    rendererKindRef,
    engineRef,
    fbSizeRef,
    imgDataRef,
    needsStaticRenderRef,
    refugePosRef,
    screenRef,
    setHud,
  ]);

  // Teclado global y limpieza de entradas al perder el foco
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

      if (
        e.code === 'KeyR' &&
        !e.repeat &&
        screenRef.current === 'playing' &&
        modalRef.current === 'none'
      ) {
        e.preventDefault();
        rotateKeyRef.current?.();
        return;
      }

      keysRef.current.add(e.code);
    };

    const onKeyUp = (e: KeyboardEvent) => {
      keysRef.current.delete(e.code);
    };

    const clearInputs = () => {
      keysRef.current.clear();
      onClearDrag();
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
  }, [onClearDrag, screenRef, setActiveModal, setMuted, setScreen, syncHudNow]);

  return {
    clearKeys: () => keysRef.current.clear(),
  };
}
