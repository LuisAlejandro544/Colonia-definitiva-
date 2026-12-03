// PauseModal.tsx — Menú de pausa del motor con información de la colonia y nueva fundación.

import { Gamepad2, Home, Image as ImageIcon, Play, RefreshCw } from 'lucide-react';

interface PauseModalProps {
  colonyName: string;
  mapSizeLabel: string;
  seed: number;
  cycle: number;
  wood: number;
  stone: number;
  food: number;
  showDpad: boolean;
  onToggleDpad: () => void;
  onResume: () => void;
  onNewColony: () => void;
  onOpenAtlas: () => void;
  onBackToTitle: () => void;
}

export function PauseModal({
  colonyName,
  mapSizeLabel,
  seed,
  cycle,
  wood,
  stone,
  food,
  showDpad,
  onToggleDpad,
  onResume,
  onNewColony,
  onOpenAtlas,
  onBackToTitle,
}: PauseModalProps) {
  return (
    <div
      className="fixed inset-0 z-40 flex items-center justify-center bg-black/65 px-4"
      role="dialog"
      aria-modal="true"
      aria-label="Juego en pausa"
    >
      <div className="engine-panel rounded-xl w-full max-w-sm p-5 flex flex-col gap-4 max-h-[92dvh] overflow-y-auto">
        <div className="flex flex-col border-b border-[#34403b] pb-3 gap-0.5">
          <div className="flex items-baseline justify-between">
            <h2 className="font-display text-xl font-bold text-[#f0eadb]">{colonyName}</h2>
            <span className="font-mono-num text-xs text-[#9dac9d]">Ciclo {cycle}</span>
          </div>
          <span className="font-mono-num text-[11px] text-[#8fa090]">
            {mapSizeLabel} · Semilla {seed}
          </span>
        </div>

        <div className="grid grid-cols-3 gap-2 text-center">
          <div className="bg-[#121716] border border-[#2f3a36] rounded-lg py-2 px-2">
            <div className="text-[11px] text-[#8d9b8d]">Madera</div>
            <div className="font-mono-num text-base font-bold text-[#e5b869]">{wood}</div>
          </div>
          <div className="bg-[#121716] border border-[#2f3a36] rounded-lg py-2 px-2">
            <div className="text-[11px] text-[#8d9b8d]">Piedra</div>
            <div className="font-mono-num text-base font-bold text-[#c2ccd0]">{stone}</div>
          </div>
          <div className="bg-[#121716] border border-[#2f3a36] rounded-lg py-2 px-2">
            <div className="text-[11px] text-[#8d9b8d]">Alimento</div>
            <div className="font-mono-num text-base font-bold text-[#df726a]">{food}</div>
          </div>
        </div>

        <div className="flex flex-col gap-2">
          <button
            type="button"
            onClick={onResume}
            className="engine-btn-primary rounded-lg px-4 py-2.5 text-sm flex items-center justify-center gap-2 cursor-pointer min-h-[44px]"
          >
            <Play className="w-4 h-4 fill-current" />
            Reanudar
          </button>
          <button
            type="button"
            onClick={onNewColony}
            className="engine-btn rounded-lg px-4 py-2.5 text-sm flex items-center justify-center gap-2 cursor-pointer min-h-[44px]"
          >
            <RefreshCw className="w-4 h-4 text-[#8bc27a]" />
            Nueva colonia aleatoria
          </button>
          <button
            type="button"
            data-testid="btn-toggle-dpad"
            onClick={onToggleDpad}
            aria-pressed={showDpad}
            className="engine-btn rounded-lg px-4 py-2.5 text-sm flex items-center justify-center gap-2 cursor-pointer min-h-[44px]"
          >
            <Gamepad2 className="w-4 h-4 text-[#8bc27a]" />
            Cruceta en pantalla: {showDpad ? 'Visible' : 'Oculta'}
          </button>
          <button
            type="button"
            onClick={onOpenAtlas}
            className="engine-btn rounded-lg px-4 py-2.5 text-sm flex items-center justify-center gap-2 cursor-pointer min-h-[44px]"
          >
            <ImageIcon className="w-4 h-4 text-[#e5b869]" />
            Ver Atlas Pixel Art (.PNG)
          </button>
          <button
            type="button"
            onClick={onBackToTitle}
            className="engine-btn rounded-lg px-4 py-2.5 text-sm flex items-center justify-center gap-2 cursor-pointer min-h-[44px]"
          >
            <Home className="w-4 h-4 text-[#9dac9d]" />
            Menú Principal
          </button>
        </div>
      </div>
    </div>
  );
}
