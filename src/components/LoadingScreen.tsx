// LoadingScreen.tsx — Pantalla de carga inicial del motor Rust 1.100.1 WASM + Lua 5.5.1.

import { EmblemSiltRaiz } from './GameIcons';

interface LoadingScreenProps {
  progress: number;
  label: string;
  error: string | null;
  onRetry: () => void;
}

export function LoadingScreen({ progress, label, error, onRetry }: LoadingScreenProps) {
  return (
    <main className="fixed inset-0 z-50 flex items-center justify-center bg-[#0d1111] px-6">
      <div className="w-full max-w-md engine-panel rounded-xl p-6 flex flex-col gap-5">
        <EmblemSiltRaiz />

        {error ? (
          <div className="flex flex-col gap-3">
            <p className="text-sm text-rose-300 font-medium">{error}</p>
            <button
              type="button"
              onClick={onRetry}
              className="engine-btn-primary rounded-lg px-4 py-2.5 text-sm cursor-pointer min-h-[44px]"
            >
              Reintentar carga del motor
            </button>
          </div>
        ) : (
          <div className="flex flex-col gap-2.5">
            <div className="flex items-center justify-between text-xs text-[#b7c2b6]">
              <span>{label}</span>
              <span className="font-mono-num font-semibold text-[#e5b869]">
                {Math.round(progress)}%
              </span>
            </div>
            <div className="h-2.5 w-full rounded-sm bg-[#161c1b] border border-[#323d39] overflow-hidden">
              <div
                className="h-full bg-[#c87f32] transition-all duration-200"
                style={{ width: `${Math.min(100, Math.max(4, progress))}%` }}
              />
            </div>
            <p className="text-xs text-[#839186]">
              Núcleo WebAssembly · Generador 64×64 / 48×48 · Vista Centinela
            </p>
          </div>
        )}
      </div>
    </main>
  );
}
