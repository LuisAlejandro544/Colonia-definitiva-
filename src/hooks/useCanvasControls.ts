// useCanvasControls.ts — Controlador modular de puntero, pinceles de mapa, paneo y zoom sobre el lienzo.
// Mantiene la regla de autonomía total: clic en modo inspección solo selecciona colonos/cultivos,
// mientras que los pinceles designan tala, minado, corte, paredes, cultivos o almacenes.

import type React from 'react';
import { MutableRefObject, useCallback, useRef } from 'react';
import { gameAudio } from '../engine/audio';
import {
  CropKindCode,
  GameScreenState,
  ZoneBrushMode,
  clientToFramebufferCoords,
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
  syncHudNow: () => void;
}

/** Provee manejadores de puntero y rueda para pintar zonas/órdenes, arrastrar cámara e inspeccionar. */
export function useCanvasControls({
  engineRef,
  canvasRef,
  fbSizeRef,
  needsStaticRenderRef,
  screen,
  activeModal,
  zoneBrush,
  selectedCrop,
  syncHudNow,
}: UseCanvasControlsParams) {
  const brushRef = useRef<ZoneBrushMode>(zoneBrush);
  const selectedCropRef = useRef<CropKindCode>(selectedCrop);
  const dragRef = useRef<{
    active: boolean;
    moved: boolean;
    startX: number;
    startY: number;
    lastX: number;
    lastY: number;
  }>({ active: false, moved: false, startX: 0, startY: 0, lastX: 0, lastY: 0 });

  brushRef.current = zoneBrush;
  selectedCropRef.current = selectedCrop;

  const clearDrag = useCallback(() => {
    dragRef.current.active = false;
  }, []);

  const applyBrushAtClient = useCallback(
    (clientX: number, clientY: number, mode: ZoneBrushMode): boolean => {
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
      } else if (mode === 'build_door') {
        changed = engineRef.current.designate_door_screen(sx, sy);
      } else if (mode === 'build_floor') {
        changed = engineRef.current.designate_floor_screen(sx, sy);
      } else if (mode === 'build_bench') {
        changed = engineRef.current.designate_carpenter_bench_screen(sx, sy);
      } else if (mode === 'add_farm') {
        changed = engineRef.current.set_farm_zone_screen(sx, sy, selectedCropRef.current);
      }
      if (changed) {
        needsStaticRenderRef.current = true;
        syncHudNow();
      }
      return changed;
    },
    [canvasRef, engineRef, fbSizeRef, needsStaticRenderRef, syncHudNow]
  );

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
      if (mode !== 'build_bench') {
        applyBrushAtClient(e.clientX, e.clientY, mode);
      }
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

  return {
    clearDrag,
    handlePointerDown,
    handlePointerMove,
    handlePointerUp,
    handleWheel,
  };
}
