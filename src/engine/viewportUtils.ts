// viewportUtils.ts — Utilidades de viewport, resolución interna pixel-art, coordenadas framebuffer,
// gesto de pellizco táctil (pinch-zoom) y solicitud de pantalla completa horizontal en móvil.

import { MAX_CAMERA_ZOOM, MIN_CAMERA_ZOOM } from './colonyConstants';

export interface InternalResolution {
  width: number;
  height: number;
}

export interface ViewportRectLike {
  left: number;
  top: number;
  width: number;
  height: number;
}

export interface FramebufferCoords {
  sx: number;
  sy: number;
}

export interface FullscreenDocumentLike {
  fullscreenElement?: Element | null;
  documentElement?: {
    requestFullscreen?: (options?: { navigationUI?: 'auto' | 'hide' | 'show' }) => Promise<void>;
  };
}

export interface ScreenOrientationLike {
  orientation?: {
    lock?: (orientation: string) => Promise<void>;
  };
}

export interface LandscapeFullscreenResult {
  fullscreenRequested: boolean;
  orientationLocked: boolean;
}

/**
 * Calcula la resolución interna del framebuffer pixel-art preservando la relación de aspecto
 * dentro de cotas nítidas para escritorio y móvil horizontal.
 */
export function computeInternalResolution(
  viewportWidth: number,
  viewportHeight: number
): InternalResolution {
  const safeW = Math.max(1, Number.isFinite(viewportWidth) ? viewportWidth : 1280);
  const safeH = Math.max(1, Number.isFinite(viewportHeight) ? viewportHeight : 720);
  const aspect = safeW / safeH;

  let width = Math.round(safeW / 2);
  width = Math.max(360, Math.min(720, width));
  let height = Math.round(width / aspect);

  if (height < 180) {
    height = 180;
    width = Math.max(360, Math.min(720, Math.round(height * aspect)));
  }

  return { width, height };
}

/**
 * Proyecta coordenadas del puntero en el DOM (clientX/clientY) al espacio del framebuffer interno.
 */
export function clientToFramebufferCoords(
  clientX: number,
  clientY: number,
  rect: ViewportRectLike,
  fbWidth: number,
  fbHeight: number
): FramebufferCoords {
  const safeRectW = Math.max(1, rect.width);
  const safeRectH = Math.max(1, rect.height);
  const safeFbW = Math.max(1, fbWidth);
  const safeFbH = Math.max(1, fbHeight);

  const nx = Math.min(1, Math.max(0, (clientX - rect.left) / safeRectW));
  const ny = Math.min(1, Math.max(0, (clientY - rect.top) / safeRectH));

  return {
    sx: Math.round(nx * safeFbW),
    sy: Math.round(ny * safeFbH),
  };
}

/**
 * Escala el nivel de zoom suavemente durante un gesto de pellizco y lo acota a los límites del motor.
 */
export function computePinchZoom(
  initialZoom: number,
  initialDist: number,
  currentDist: number
): number {
  const clampedInitial = Math.min(MAX_CAMERA_ZOOM, Math.max(MIN_CAMERA_ZOOM, initialZoom));
  if (
    !Number.isFinite(initialDist) ||
    !Number.isFinite(currentDist) ||
    initialDist <= 0 ||
    currentDist <= 0
  ) {
    return clampedInitial;
  }
  const scaled = clampedInitial * (currentDist / initialDist);
  return Math.min(MAX_CAMERA_ZOOM, Math.max(MIN_CAMERA_ZOOM, Number(scaled.toFixed(4))));
}

/**
 * Determina si debe mostrarse el aviso para girar a formato horizontal en pantallas móviles verticales.
 */
export function isPortraitWarningNeeded(viewportWidth: number, viewportHeight: number): boolean {
  return viewportWidth < 768 && viewportHeight > viewportWidth;
}

/**
 * Solicita pantalla completa y bloqueo de orientación horizontal de forma segura y tolerante a fallos.
 */
export async function requestLandscapeFullscreen(
  doc: FullscreenDocumentLike | undefined = typeof document !== 'undefined'
    ? (document as unknown as FullscreenDocumentLike)
    : undefined,
  scr: ScreenOrientationLike | undefined = typeof screen !== 'undefined'
    ? (screen as unknown as ScreenOrientationLike)
    : undefined
): Promise<LandscapeFullscreenResult> {
  let fullscreenRequested = false;
  let orientationLocked = false;

  if (doc) {
    if (doc.fullscreenElement) {
      fullscreenRequested = true;
    } else if (typeof doc.documentElement?.requestFullscreen === 'function') {
      try {
        await doc.documentElement.requestFullscreen({ navigationUI: 'hide' });
        fullscreenRequested = true;
      } catch {
        fullscreenRequested = false;
      }
    }
  }

  if (typeof scr?.orientation?.lock === 'function') {
    try {
      await scr.orientation.lock('landscape');
      orientationLocked = true;
    } catch {
      orientationLocked = false;
    }
  }

  return { fullscreenRequested, orientationLocked };
}
