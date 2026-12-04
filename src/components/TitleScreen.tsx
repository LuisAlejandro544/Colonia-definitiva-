// TitleScreen.tsx — Menú principal sobre cámara viva en Vista Centinela.
// Diseñado en formato horizontal cómodo para móvil y PC; permite fundar colonia o reanudar desde OPFS.

import { useEffect, useState } from 'react';
import { FileCode2, FolderOpen, Image as ImageIcon, Play, Trash2, X } from 'lucide-react';
import {
  SavedColonySlotMeta,
  deleteColonyFromOpfs,
  formatSaveTimestampEs,
  isOpfsSupported,
  listColonySaves,
} from '../engine/opfsStorage';
import { EmblemSiltRaiz } from './GameIcons';

interface TitleScreenProps {
  rustVersion: string;
  luaVersion: string;
  onStartSetup: () => void;
  onLoadSavedColony: (payload: string) => boolean;
  onOpenAtlas: () => void;
  onOpenLua: () => void;
}

export function TitleScreen({
  rustVersion,
  luaVersion,
  onStartSetup,
  onLoadSavedColony,
  onOpenAtlas,
  onOpenLua,
}: TitleScreenProps) {
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [saves, setSaves] = useState<SavedColonySlotMeta[]>([]);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const opfsReady = isOpfsSupported();

  useEffect(() => {
    let active = true;
    if (!opfsReady) return;
    void listColonySaves().then((list) => {
      if (active) setSaves(list);
    });
    return () => {
      active = false;
    };
  }, [opfsReady, drawerOpen]);

  const handleLoad = (slot: SavedColonySlotMeta) => {
    if (!onLoadSavedColony(slot.payload)) {
      setErrorMsg('No se pudo restaurar la partida seleccionada.');
    }
  };

  const handleDelete = async (slot: SavedColonySlotMeta) => {
    await deleteColonyFromOpfs(slot.slotId);
    const updated = await listColonySaves();
    setSaves(updated);
  };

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

      <div className="relative z-10 flex-1 flex items-center px-5 sm:px-10 py-4 overflow-y-auto">
        <div className="w-full max-w-md flex flex-col gap-4 pointer-events-auto">
          <EmblemSiltRaiz />

          <p className="text-sm text-[#c7cfc2] leading-relaxed max-w-sm">
            Funda tu colonia autónoma junto a ríos de agua dulce. Tus colonos equipan herramientas,
            abastecen materiales a pie de obra, tallan mesas orientables y gestionan su sed e
            inventarios por cuenta propia.
          </p>

          {/* Botones principales del menú (<= 4 acciones) */}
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

            {opfsReady && (
              <button
                type="button"
                data-testid="btn-title-load-opfs"
                onClick={() => {
                  setErrorMsg(null);
                  setDrawerOpen((o) => !o);
                }}
                aria-expanded={drawerOpen}
                className="engine-btn rounded-lg px-4 py-3 text-xs sm:text-sm font-semibold flex items-center gap-2 cursor-pointer min-h-[44px] whitespace-nowrap"
              >
                <FolderOpen className="w-4 h-4 text-[#e5b869]" />
                <span>{saves.length > 0 ? `Cargar (${saves.length})` : 'Cargar OPFS'}</span>
              </button>
            )}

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

          {drawerOpen && (
            <div
              data-testid="title-opfs-drawer"
              className="engine-panel rounded-xl p-3 flex flex-col gap-2 max-w-md shadow-2xl"
            >
              <div className="flex items-center justify-between border-b border-[#34403b] pb-1.5">
                <span className="text-xs font-bold text-[#f0eadb]">
                  Partidas guardadas en el navegador (OPFS)
                </span>
                <button
                  type="button"
                  onClick={() => setDrawerOpen(false)}
                  aria-label="Cerrar lista de partidas guardadas"
                  className="engine-btn rounded p-1 cursor-pointer min-h-[26px] min-w-[26px] flex items-center justify-center"
                >
                  <X className="w-3.5 h-3.5" />
                </button>
              </div>

              {errorMsg && <p className="text-[11px] text-[#ea7a72]">{errorMsg}</p>}

              {saves.length === 0 ? (
                <p className="text-xs text-[#9dac9d] py-1">
                  Aún no hay colonias guardadas. Inicia una partida y usa Pausa → Guardar en OPFS.
                </p>
              ) : (
                <div className="flex flex-col gap-1.5 max-h-40 overflow-y-auto pr-0.5">
                  {saves.map((s) => (
                    <div
                      key={s.slotId}
                      className="bg-[#121716] border border-[#2d3834] rounded-lg px-2.5 py-2 flex items-center justify-between gap-2 text-xs"
                    >
                      <div className="min-w-0">
                        <div className="font-semibold text-[#f0eadb] truncate">{s.colonyName}</div>
                        <div className="font-mono-num text-[10px] text-[#95a395] truncate">
                          {s.biomeName} · Ciclo {s.cycle} · {formatSaveTimestampEs(s.savedAtMs)}
                        </div>
                      </div>
                      <div className="flex items-center gap-1 shrink-0">
                        <button
                          type="button"
                          data-testid={`title-opfs-load-${s.slotId}`}
                          onClick={() => handleLoad(s)}
                          className="engine-btn-primary rounded px-2.5 py-1 text-[11px] font-semibold cursor-pointer min-h-[28px]"
                        >
                          Cargar
                        </button>
                        <button
                          type="button"
                          onClick={() => void handleDelete(s)}
                          aria-label={`Eliminar partida ${s.colonyName}`}
                          className="engine-btn rounded p-1 text-[#ea7a72] cursor-pointer min-h-[28px] min-w-[28px] flex items-center justify-center"
                        >
                          <Trash2 className="w-3.5 h-3.5" />
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>
      </div>

      {/* Línea única de controles y motor en el margen inferior */}
      <footer className="relative z-10 px-5 sm:px-10 py-2.5 flex flex-wrap items-center justify-between gap-2 text-xs text-[#95a395]">
        <span>
          WASD o Arrastrar Mover cámara · R Rotar mesa · Rueda Zoom · P Pausa
        </span>
        <span className="font-mono-num text-[#b8c4b4]">
          {rustVersion} · {luaVersion} · Sprites 64×64 / 48×48
        </span>
      </footer>
    </div>
  );
}
