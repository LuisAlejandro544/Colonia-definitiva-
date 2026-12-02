// TitleScreen.tsx — Menú principal sobre cámara viva en Vista Centinela.
// Diseñado en formato horizontal cómodo para móvil y PC; al iniciar abre la configuración de colonia.

import { FileCode2, Image as ImageIcon, Play } from 'lucide-react';
import { EmblemSiltRaiz } from './GameIcons';

interface TitleScreenProps {
  rustVersion: string;
  luaVersion: string;
  onStartSetup: () => void;
  onOpenAtlas: () => void;
  onOpenLua: () => void;
}

export function TitleScreen({
  rustVersion,
  luaVersion,
  onStartSetup,
  onOpenAtlas,
  onOpenLua,
}: TitleScreenProps) {
  return (
    <div className="fixed inset-0 z-20 flex flex-col justify-between pointer-events-none">
      {/* Degradado lateral calmado para lectura limpia sin tapar el mundo vivo a la derecha */}
      <div
        className="absolute inset-0 pointer-events-none"
        style={{
          background:
            'linear-gradient(90deg, rgba(11,15,15,0.92) 0%, rgba(11,15,15,0.72) 44%, rgba(11,15,15,0.18) 100%)',
        }}
      />

      <div className="relative z-10 flex-1 flex items-center px-5 sm:px-10 py-4">
        <div className="w-full max-w-md flex flex-col gap-5 pointer-events-auto">
          <EmblemSiltRaiz />

          <p className="text-sm text-[#c7cfc2] leading-relaxed max-w-sm">
            Funda tu colonia autónoma sobre islas generadas con semilla aleatoria. Observa cómo tus
            colonos equipan palas, picos, espadas, hachas y azadas, recogen objetos del suelo y los
            organizan en las zonas de almacenamiento que definas.
          </p>

          {/* Botones principales del menú (<= 3 acciones) */}
          <div className="flex flex-wrap items-center gap-2.5">
            <button
              type="button"
              data-start="true"
              onClick={onStartSetup}
              className="engine-btn-primary rounded-lg px-5 py-3 text-sm flex items-center gap-2 cursor-pointer min-h-[44px] whitespace-nowrap"
            >
              <Play className="w-4 h-4 fill-current" />
              Iniciar Colonia
            </button>

            <button
              type="button"
              onClick={onOpenAtlas}
              className="engine-btn rounded-lg px-4 py-3 text-xs sm:text-sm font-semibold flex items-center gap-2 cursor-pointer min-h-[44px] whitespace-nowrap"
            >
              <ImageIcon className="w-4 h-4 text-[#8bc27a]" />
              Atlas .PNG
            </button>

            <button
              type="button"
              onClick={onOpenLua}
              className="engine-btn rounded-lg px-4 py-3 text-xs sm:text-sm font-semibold flex items-center gap-2 cursor-pointer min-h-[44px] whitespace-nowrap"
            >
              <FileCode2 className="w-4 h-4 text-[#e5b869]" />
              {luaVersion}
            </button>
          </div>
        </div>
      </div>

      {/* Línea única de controles y motor en el margen inferior */}
      <footer className="relative z-10 px-5 sm:px-10 py-2.5 flex flex-wrap items-center justify-between gap-2 text-xs text-[#95a395]">
        <span>
          WASD o Arrastrar Mover cámara · Clic Inspeccionar o Pintar zonas · Rueda Zoom · P Pausa
        </span>
        <span className="font-mono-num text-[#b8c4b4]">
          {rustVersion} · {luaVersion} · Sprites 64×64 / 48×48
        </span>
      </footer>
    </div>
  );
}
