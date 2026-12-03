// useCanvasControls.ts — Controlador modular de puntero, arrastre táctico estilo RimWorld, paneo y zoom por pellizco.
// Mantiene la autonomía total de los colonos: el modo Inspección abre manuales/inspectores y los pinceles
// muestran una previsualización en línea, rectángulo o loseta única antes de confirmar al soltar.

import type React from 'react';
import { MutableRefObject, useCallback, useEffect, useRef, useState } from 'react';
import { gameAudio } from '../engine/audio';
import {
  CropKindCode,
  DragSelectionSummary,
  GameScreenState,
  ZoneBrushMode,
  clientToFramebufferCoords,
  computePinchZoom,
  getBrushToolCode,
  getDragSelectionSummary,
} from '../engine/gameState';
import type { ColonyEngine } from '../wasm-pkg/silt_raiz_engine.js';
import type { ActiveModalKind } from './useGameLoop';

interface UseCanvasControlsParams {
  engineRef: MutableRefObject<ColonyEngine | null>;
  canvasRef: MutableRefObject<HTMLCanvasElement | null>;
  fbSizeRef: MutableRefObject<{ width: number; height: number }>;
  needsStaticRenderRef: MutableRefObject<boolean>;
  screen: GameScreenState;
  activeModal: ActiveModalKind;
  zoneBrush: ZoneBrushMode;
  selectedCrop: CropKindCode;
  gridW: number;
  gridH: number;
  syncHudNow: () => void;
}

/** Provee manejadores de puntero, arrastre RimWorld, pellizco táctil y rueda sobre el lienzo. */
export function useCanvasControls({
  engineRef,
  canvasRef,
  fbSizeRef,
  needsStaticRenderRef,
  screen,
  activeModal,
  zoneBrush,
  selectedCrop,
  gridW,
  gridH,
  syncHudNow,
}: UseCanvasControlsParams) {
  const brushRef = useRef<ZoneBrushMode>(zoneBrush);
  const selectedCropRef = useRef<CropKindCode>(selectedCrop);
  const gridSizeRef = useRef<{ w: number; h: number }>({ w: gridW, h: gridH });
  const activePointersRef = useRef<Map<number, { x: number; y: number }>>(new Map());
  const pinchRef = useRef<{ active: boolean; initialDist: number; initialZoom: number }>({
    active: false,
    initialDist: 0,
    initialZoom: 1,
  });
  const lastPinchHudSyncRef = useRef<number>(0);

  const panDragRef = useRef<{
    active: boolean;
    moved: boolean;
    startX: number;
    startY: number;
    lastX: number;
    lastY: number;
  }>({ active: false, moved: false, startX: 0, startY: 0, lastX: 0, lastY: 0 });

  const brushDragRef = useRef<{
    active: boolean;
    mode: ZoneBrushMode;
    toolCode: number;
    startX: number;
    startY: number;
    curX: number;
    curY: number;
  }>({
    active: false,
    mode: 'inspect',
    toolCode: 0,
    startX: 0,
    startY: 0,
    curX: 0,
    curY: 0,
  });

  const [dragSummary, setDragSummary] = useState<DragSelectionSummary | null>(null);

  brushRef.current = zoneBrush;
  selectedCropRef.current = selectedCrop;
  gridSizeRef.current = { w: Math.max(1, gridW), h: Math.max(1, gridH) };

  const cancelBrushPreview = useCallback(() => {
    brushDragRef.current.active = false;
    setDragSummary(null);
    if (engineRef.current) {
      engineRef.current.set_drag_preview(false, 0, 0, 0, 0, 0);
      needsStaticRenderRef.current = true;
    }
  }, [engineRef, needsStaticRenderRef]);

  useEffect(() => {
    if (zoneBrush === 'inspect' && brushDragRef.current.active) {
      cancelBrushPreview();
    }
  }, [zoneBrush, cancelBrushPreview]);

  const clearDrag = useCallback(() => {
    panDragRef.current.active = false;
    activePointersRef.current.clear();
    pinchRef.current.active = false;
    cancelBrushPreview();
  }, [cancelBrushPreview]);

  const clientToTileCoords = useCallback(
    (clientX: number, clientY: number): { tx: number; ty: number; sx: number; sy: number } | null => {
      if (!engineRef.current || !canvasRef.current) return null;
      const rect = canvasRef.current.getBoundingClientRect();
      const { sx, sy } = clientToFramebufferCoords(
        clientX,
        clientY,
        rect,
        fbSizeRef.current.width,
        fbSizeRef.current.height
      );
      const tx = engineRef.current.screen_to_tile_x(sx, sy);
      const ty = engineRef.current.screen_to_tile_y(sx, sy);
      return { tx, ty, sx, sy };
    },
    [canvasRef, engineRef, fbSizeRef]
  );

  const handlePointerDown = (e: React.PointerEvent<HTMLCanvasElement>) => {
    if (screen !== 'playing' || activeModal !== 'none') return;
    try {
      e.currentTarget.setPointerCapture(e.pointerId);
    } catch {
      // Ignorar si el navegador no soporta captura en punteros sintéticos
    }
    activePointersRef.current.set(e.pointerId, { x: e.clientX, y: e.clientY });

    // Si hay dos o más dedos sobre la pantalla, cancelar cualquier trazado y activar pellizco para zoom
    if (activePointersRef.current.size >= 2) {
      panDragRef.current.active = false;
      cancelBrushPreview();
      const pts = Array.from(activePointersRef.current.values());
      const dist = Math.hypot(pts[1].x - pts[0].x, pts[1].y - pts[0].y);
      pinchRef.current = {
        active: true,
        initialDist: Math.max(1, dist),
        initialZoom: engineRef.current?.get_zoom() ?? 1,
      };
      return;
    }

    const mode = brushRef.current;
    const isCameraPanGesture =
      mode === 'inspect' || e.button === 1 || e.button === 2 || e.shiftKey;

    if (isCameraPanGesture) {
      panDragRef.current = {
        active: true,
        moved: false,
        startX: e.clientX,
        startY: e.clientY,
        lastX: e.clientX,
        lastY: e.clientY,
      };
      return;
    }

    // Arrastre estilo RimWorld: iniciar previsualización desde la loseta inicial
    const hit = clientToTileCoords(e.clientX, e.clientY);
    if (!hit || !engineRef.current) return;
    const toolCode = getBrushToolCode(mode);
    if (toolCode <= 0) return;

    brushDragRef.current = {
      active: true,
      mode,
      toolCode,
      startX: hit.tx,
      startY: hit.ty,
      curX: hit.tx,
      curY: hit.ty,
    };
    engineRef.current.set_drag_preview(true, toolCode, hit.tx, hit.ty, hit.tx, hit.ty);
    needsStaticRenderRef.current = true;
    setDragSummary(
      getDragSelectionSummary(
        mode,
        hit.tx,
        hit.ty,
        hit.tx,
        hit.ty,
        gridSizeRef.current.w,
        gridSizeRef.current.h
      )
    );
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLCanvasElement>) => {
    if (activePointersRef.current.has(e.pointerId)) {
      activePointersRef.current.set(e.pointerId, { x: e.clientX, y: e.clientY });
    }

    if (
      pinchRef.current.active &&
      activePointersRef.current.size >= 2 &&
      screen === 'playing' &&
      engineRef.current
    ) {
      const pts = Array.from(activePointersRef.current.values());
      const curDist = Math.hypot(pts[1].x - pts[0].x, pts[1].y - pts[0].y);
      const nextZoom = computePinchZoom(
        pinchRef.current.initialZoom,
        pinchRef.current.initialDist,
        curDist
      );
      engineRef.current.set_zoom(nextZoom);
      needsStaticRenderRef.current = true;
      const now = Date.now();
      if (now - lastPinchHudSyncRef.current > 120) {
        lastPinchHudSyncRef.current = now;
        syncHudNow();
      }
      return;
    }

    if (screen !== 'playing') return;

    if (brushDragRef.current.active && engineRef.current) {
      const hit = clientToTileCoords(e.clientX, e.clientY);
      if (!hit) return;
      if (hit.tx !== brushDragRef.current.curX || hit.ty !== brushDragRef.current.curY) {
        brushDragRef.current.curX = hit.tx;
        brushDragRef.current.curY = hit.ty;
        const { toolCode, startX, startY, mode } = brushDragRef.current;
        engineRef.current.set_drag_preview(true, toolCode, startX, startY, hit.tx, hit.ty);
        needsStaticRenderRef.current = true;
        setDragSummary(
          getDragSelectionSummary(
            mode,
            startX,
            startY,
            hit.tx,
            hit.ty,
            gridSizeRef.current.w,
            gridSizeRef.current.h
          )
        );
      }
      return;
    }

    if (!panDragRef.current.active) return;

    const dx = e.clientX - panDragRef.current.lastX;
    const dy = e.clientY - panDragRef.current.lastY;
    const totalDist = Math.hypot(
      e.clientX - panDragRef.current.startX,
      e.clientY - panDragRef.current.startY
    );
    if (totalDist > 6) {
      panDragRef.current.moved = true;
    }
    panDragRef.current.lastX = e.clientX;
    panDragRef.current.lastY = e.clientY;

    if (panDragRef.current.moved && engineRef.current && canvasRef.current) {
      const rect = canvasRef.current.getBoundingClientRect();
      const scaleX = fbSizeRef.current.width / Math.max(1, rect.width);
      const scaleY = fbSizeRef.current.height / Math.max(1, rect.height);
      engineRef.current.pan_camera(-dx * scaleX, -dy * scaleY);
      needsStaticRenderRef.current = true;
    }
  };

  const handlePointerUp = (e: React.PointerEvent<HTMLCanvasElement>) => {
    activePointersRef.current.delete(e.pointerId);

    if (pinchRef.current.active) {
      if (activePointersRef.current.size < 2) {
        pinchRef.current.active = false;
        panDragRef.current.active = false;
        cancelBrushPreview();
        syncHudNow();
      }
      return;
    }

    if (brushDragRef.current.active) {
      const { mode, toolCode, startX, startY, curX, curY } = brushDragRef.current;
      let finalX = curX;
      let finalY = curY;
      if (e.type !== 'pointercancel') {
        const hit = clientToTileCoords(e.clientX, e.clientY);
        if (hit) {
          finalX = hit.tx;
          finalY = hit.ty;
        }
      }
      brushDragRef.current.active = false;
      setDragSummary(null);

      if (e.type !== 'pointercancel' && screen === 'playing' && engineRef.current) {
        const changed = engineRef.current.commit_drag_brush(
          toolCode,
          startX,
          startY,
          finalX,
          finalY,
          selectedCropRef.current
        );
        needsStaticRenderRef.current = true;
        if (changed) {
          if (mode === 'remove_zone') gameAudio.playClick();
          else gameAudio.playAssign();
        }
        syncHudNow();
      } else {
        engineRef.current?.set_drag_preview(false, 0, 0, 0, 0, 0);
        needsStaticRenderRef.current = true;
      }
      return;
    }

    if (!panDragRef.current.active) return;
    const wasMoved = panDragRef.current.moved;
    panDragRef.current.active = false;
    if (
      e.type !== 'pointercancel' &&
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
      needsStaticRenderRef.current = true;
      syncHudNow();
    }
  };

  const handleWheel = (e: React.WheelEvent<HTMLCanvasElement>) => {
    if (screen !== 'playing' || !engineRef.current) return;
    const cur = engineRef.current.get_zoom();
    const delta = e.deltaY > 0 ? -0.15 : 0.15;
    engineRef.current.set_zoom(cur + delta);
    needsStaticRenderRef.current = true;
    syncHudNow();
  };

  return {
    dragSummary,
    clearDrag,
    handlePointerDown,
    handlePointerMove,
    handlePointerUp,
    handlePointerCancel: handlePointerUp,
    handleWheel,
  };
}
