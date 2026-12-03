// AtlasModal.tsx — Visor y descargador de archivos .PNG generados nativamente dentro de Rust WASM.
// Muestra tanto el Atlas Pixel Art (64x64 tierra/piedra/mar/árboles + 48x48 arbustos/colonos con manos)
// como el Mapa de la semilla actual.

import { Download, X } from 'lucide-react';
import { useEffect, useState } from 'react';

interface AtlasModalProps {
  seed: number;
  getAtlasPng: () => Uint8Array;
  getWorldPng: () => Uint8Array;
  onClose: () => void;
}

export function AtlasModal({ seed, getAtlasPng, getWorldPng, onClose }: AtlasModalProps) {
  const [tab, setTab] = useState<'atlas' | 'world'>('atlas');
  const [zoom, setZoom] = useState<1 | 2>(1);
  const [atlasUrl, setAtlasUrl] = useState<string>('');
  const [worldUrl, setWorldUrl] = useState<string>('');

  useEffect(() => {
    const aBytes = getAtlasPng();
    const wBytes = getWorldPng();
    const aBlob = new Blob([new Uint8Array(aBytes)], { type: 'image/png' });
    const wBlob = new Blob([new Uint8Array(wBytes)], { type: 'image/png' });
    const aUrl = URL.createObjectURL(aBlob);
    const wUrl = URL.createObjectURL(wBlob);
    setAtlasUrl(aUrl);
    setWorldUrl(wUrl);
    return () => {
      URL.revokeObjectURL(aUrl);
      URL.revokeObjectURL(wUrl);
    };
  }, [seed, getAtlasPng, getWorldPng]);

  const activeUrl = tab === 'atlas' ? atlasUrl : worldUrl;
  const downloadName = tab === 'atlas' ? `silt_raiz_atlas_${seed}.png` : `silt_raiz_mapa_${seed}.png`;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-3 sm:p-6"
      role="dialog"
      aria-modal="true"
      aria-label="Visor de Atlas Pixel Art PNG"
    >
      <div className="engine-panel rounded-xl w-full max-w-4xl max-h-[92vh] flex flex-col overflow-hidden">
        <div className="flex flex-wrap items-center justify-between gap-2 px-4 py-3 border-b border-[#34403b]">
          <div className="flex items-center gap-3">
            <h2 className="font-display text-lg font-bold text-[#f0eadb]">
              Renderizado .PNG desde Rust WASM
            </h2>
            <div className="flex items-center gap-1 bg-[#121716] p-1 rounded-lg border border-[#303c37]">
              <button
                type="button"
                onClick={() => setTab('atlas')}
                className={`px-3 py-1 rounded text-xs font-semibold cursor-pointer whitespace-nowrap ${
                  tab === 'atlas' ? 'bg-[#c87f32] text-[#121514]' : 'text-[#b4c0b2] hover:text-white'
                }`}
              >
                Atlas 64×64 / 48×48
              </button>
              <button
                type="button"
                onClick={() => setTab('world')}
                className={`px-3 py-1 rounded text-xs font-semibold cursor-pointer whitespace-nowrap ${
                  tab === 'world' ? 'bg-[#c87f32] text-[#121514]' : 'text-[#b4c0b2] hover:text-white'
                }`}
              >
                Mapa Semilla {seed}
              </button>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => setZoom(zoom === 1 ? 2 : 1)}
              className="engine-btn rounded px-3 py-1.5 text-xs font-mono-num font-semibold cursor-pointer min-h-[36px]"
            >
              Zoom {zoom}x
            </button>
            {activeUrl && (
              <a
                href={activeUrl}
                download={downloadName}
                className="engine-btn-primary rounded px-3 py-1.5 text-xs flex items-center gap-1.5 cursor-pointer min-h-[36px] whitespace-nowrap"
              >
                <Download className="w-3.5 h-3.5" />
                Descargar .PNG
              </a>
            )}
            <button
              type="button"
              onClick={onClose}
              aria-label="Cerrar visor PNG"
              className="engine-btn rounded p-2 cursor-pointer min-h-[36px] min-w-[36px] flex items-center justify-center"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        <div className="flex-1 overflow-auto p-4 bg-[#101414] flex flex-col items-center gap-3">
          {activeUrl ? (
            <img
              src={activeUrl}
              alt={
                tab === 'atlas'
                  ? 'Hoja de sprites pixel art 64x64 y 48x48 generada en Rust'
                  : `Mapa procedural de la semilla ${seed}`
              }
              className="pixel-canvas border border-[#3a4742] rounded"
              style={{
                width: tab === 'atlas' ? `${592 * zoom}px` : `${264 * zoom}px`,
                maxWidth: zoom === 1 ? '100%' : 'none',
                height: 'auto',
              }}
            />
          ) : (
            <div className="text-sm text-[#95a395] py-12">Codificando imagen .PNG en WebAssembly...</div>
          )}

          {tab === 'atlas' ? (
            <p className="text-xs text-[#9fb09e] text-center max-w-2xl">
              Fila 1: Tierra (4 biomas · 64×64) y Piedra (4 variantes 64×64) · Fila 2: Mar sereno y 4 Árboles (Roble,
              Pino, Sauce, Palma · 64×64) · Fila 3: Refugio, Arbustos y Recursos · Fila 4: Herramientas 48×48 (Pala,
              Pico, Espada, Hacha, Azada), Palos y Maderas · Filas 5–6: Colonos humanos (incluye Cincel de Masón) · Fila
              7: Paredes conectadas 64×64 · Fila 8: Carpintería · Fila 9: Arena, Papas, Zanahorias y Semillas · Fila 10:
              Cantería (Mesa de Cantero, Horno, Estatua 64×64; Carbón, Mena de Carbón, Cincel, Ladrillos 48×48) · Fila 11:
              Brote 48×48 y crecimiento arbóreo en 3 etapas (Pequeño → Mediano → Grande) (592×848).
            </p>
          ) : (
            <p className="text-xs text-[#9fb09e] text-center">
              Distribución completa de mar, lagos interiores, costas, mesetas de piedra y refugio central para la semilla{' '}
              <span className="font-mono-num text-[#e5b869]">{seed}</span>.
            </p>
          )}
        </div>
      </div>
    </div>
  );
}
