// CameraDpad.tsx — Cruceta direccional compacta para desplazar la cámara desde pantalla táctil o escritorio.

import { ArrowDown, ArrowLeft, ArrowRight, ArrowUp } from 'lucide-react';

interface CameraDpadProps {
  onPanStep: (dx: number, dy: number) => void;
}

/** Cruceta 3x3 en la esquina inferior derecha del HUD para mover la cámara libremente. */
export function CameraDpad({ onPanStep }: CameraDpadProps) {
  return (
    <div className="engine-panel rounded-lg p-1 grid grid-cols-3 gap-0.5 sm:gap-1 pointer-events-auto shrink-0">
      <div />
      <button
        type="button"
        onClick={() => onPanStep(0, -110)}
        aria-label="Mover cámara arriba"
        className="engine-btn rounded p-1.5 cursor-pointer min-h-[34px] min-w-[34px] sm:min-h-[36px] sm:min-w-[36px] flex items-center justify-center"
      >
        <ArrowUp className="w-4 h-4" />
      </button>
      <div />
      <button
        type="button"
        onClick={() => onPanStep(-110, 0)}
        aria-label="Mover cámara izquierda"
        className="engine-btn rounded p-1.5 cursor-pointer min-h-[34px] min-w-[34px] sm:min-h-[36px] sm:min-w-[36px] flex items-center justify-center"
      >
        <ArrowLeft className="w-4 h-4" />
      </button>
      <button
        type="button"
        onClick={() => onPanStep(0, 110)}
        aria-label="Mover cámara abajo"
        className="engine-btn rounded p-1.5 cursor-pointer min-h-[34px] min-w-[34px] sm:min-h-[36px] sm:min-w-[36px] flex items-center justify-center"
      >
        <ArrowDown className="w-4 h-4" />
      </button>
      <button
        type="button"
        onClick={() => onPanStep(110, 0)}
        aria-label="Mover cámara derecha"
        className="engine-btn rounded p-1.5 cursor-pointer min-h-[34px] min-w-[34px] sm:min-h-[36px] sm:min-w-[36px] flex items-center justify-center"
      >
        <ArrowRight className="w-4 h-4" />
      </button>
    </div>
  );
}
