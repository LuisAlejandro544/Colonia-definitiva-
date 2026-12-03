// viewportUtils.ts — Utilidades de resolución pixel-art, proyección de puntero, pellizco táctil
// y bloqueo seguro de orientación horizontal en pantalla completa para móvil.

import { MAX_CAMERA_ZOOM, MIN_CAMERA_ZOOM } from './colonyConstants';

/** Calcula el zoom objetivo de cámara a partir de un gesto táctil de pellizco entre dos dedos. */
export function computePinchZoom(
  initialZoom: number,
  initialDistance: number,
  currentDistance: number,
  minZoom = MIN_CAMERA_ZOOM,
  maxZoom = MAX_CAMERA_ZOOM
): number {
  const safeInitZoom = Math.min(maxZoom, Math.max(minZoom, Number.isFinite(initialZoom) ? initialZoom : 1));
  if (
    !Number.isFinite(initialDistance) ||
    !Number.isFinite(currentDistance) ||
    initialDistance <= 1 ||
    currentDistance <= 0
  ) {
    return safeInitZoom;
  }
  const scaled = safeInitZoom * (currentDistance / initialDistance);
  return Math.min(maxZoom, Math.max(minZoom, Number(scaled.toFixed(3))));
}

/** Calcula la resolución interna del framebuffer respetando relación de aspecto y límites pixel art. */
export function computeInternalResolution(
  viewportW: number,
  viewportH: number
): { width: number; height: number } {
  const safeW = Math.max(320, viewportW);
  const safeH = Math.max(200, viewportH);
  const targetW = Math.min(720, Math.max(360, Math.floor(safeW / 2)));
  const ratio = safeH / safeW;
  const targetH = Math.max(180, Math.round(targetW * ratio));
  return { width: targetW, height: targetH };
}

/** Proyecta coordenadas de puntero del navegador al espacio interno del framebuffer. */
export function clientToFramebufferCoords(
  clientX: number,
  clientY: number,
  rect: { left: number; top: number; width: number; height: number },
  fbWidth: number,
  fbHeight: number
): { sx: number; sy: number } {
  const w = Math.max(1, rect.width);
  const h = Math.max(1, rect.height);
  const sx = ((clientX - rect.left) / w) * fbWidth;
  const sy = ((clientY - rect.top) / h) * fbHeight;
  return { sx, sy };
}

/** Detecta si un dispositivo móvil está en orientación vertical y conviene sugerir modo horizontal. */
export function isPortraitWarningNeeded(width: number, height: number): boolean {
  return width < 768 && height > width * 1.05;
}

export interface FullscreenOrientationResult {
  fullscreenRequested: boolean;
  orientationLocked: boolean;
}

interface FullscreenTargetLike {
  requestFullscreen?: (options?: { navigationUI?: 'hide' | 'show' | 'auto' }) => Promise<void>;
  webkitRequestFullscreen?: () => Promise<void> | void;
}

interface DocumentFullscreenLike {
  fullscreenElement?: Element | null;
  documentElement?: FullscreenTargetLike | null;
}

interface ScreenOrientationLike {
  orientation?: {
    lock?: (orientation: 'landscape' | 'landscape-primary') => Promise<void>;
  } | null;
}

/**
 * Solicita pantalla completa ocultando la barra de navegación del móvil y bloquea orientación horizontal.
 * Maneja de forma segura navegadores sin soporte completo de Orientation Lock API.
 */
export async function requestLandscapeFullscreen(
  doc: DocumentFullscreenLike | undefined = typeof document !== 'undefined' ? document : undefined,
  scr: ScreenOrientationLike | undefined = typeof screen !== 'undefined' ? screen : undefined
): Promise<FullscreenOrientationResult> {
  let fullscreenRequested = false;
  let orientationLocked = false;

  const root = doc?.documentElement;
  if (root && !doc?.fullscreenElement) {
    try {
      if (typeof root.requestFullscreen === 'function') {
        await root.requestFullscreen({ navigationUI: 'hide' });
        fullscreenRequested = true;
      } else if (typeof root.webkitRequestFullscreen === 'function') {
        await root.webkitRequestFullscreen();
        fullscreenRequested = true;
      }
    } catch {
      fullscreenRequested = false;
    }
  } else if (doc?.fullscreenElement) {
    fullscreenRequested = true;
  }

  if (scr?.orientation && typeof scr.orientation.lock === 'function') {
    try {
      await scr.orientation.lock('landscape');
      orientationLocked = true;
    } catch {
      orientationLocked = false;
    }
  }

  return { fullscreenRequested, orientationLocked };
}
