// PauseModal.tsx — Menú de pausa del motor con información de la colonia, guardado local OPFS y nueva fundación.

import { useEffect, useState } from 'react';
import {
  FolderOpen,
  Gamepad2,
  HardDrive,
  Home,
  Image as ImageIcon,
  Play,
  RefreshCw,
  Save,
  Trash2,
} from 'lucide-react';
import {
  SavedColonySlotMeta,
  deleteColonyFromOpfs,
  formatSaveTimestampEs,
  isOpfsSupported,
  listColonySaves,
  saveColonyToOpfs,
} from '../engine/opfsStorage';

interface PauseModalProps {
  colonyName: string;
  biomeName: string;
  mapSizeLabel: string;
  seed: number;
  cycle: number;
  colonists: number;
  wood: number;
  stone: number;
  food: number;
  showDpad: boolean;
  onToggleDpad: () => void;
  onResume: () => void;
  onNewColony: () => void;
  onOpenAtlas: () => void;
  onBackToTitle: () => void;
  onExportSaveData: () => string | null;
  onLoadSaveData: (payload: string) => boolean;
}

export function PauseModal({
  colonyName,
  biomeName,
  mapSizeLabel,
  seed,
  cycle,
  colonists,
  wood,
  stone,
  food,
  showDpad,
  onToggleDpad,
  onResume,
  onNewColony,
  onOpenAtlas,
  onBackToTitle,
  onExportSaveData,
  onLoadSaveData,
}: PauseModalProps) {
  const [slotName, setSlotName] = useState(colonyName);
  const [saves, setSaves] = useState<SavedColonySlotMeta[]>([]);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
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
  }, [opfsReady]);

  const handleSaveOpfs = async () => {
    if (!opfsReady || busy) return;
    const payload = onExportSaveData();
    if (!payload) {
      setStatusMsg('No se pudo serializar el estado actual de la colonia.');
      return;
    }
    setBusy(true);
    try {
      const saved = await saveColonyToOpfs({
        slotName: slotName.trim() || colonyName,
        colonyName,
        biomeName,
        mapSizeLabel,
        seed,
        cycle,
        colonists,
        payload,
      });
      const updated = await listColonySaves();
      setSaves(updated);
      setStatusMsg(`Colonia guardada en OPFS (${saved.slotId}).`);
    } catch {
      setStatusMsg('Error al guardar en OPFS del navegador.');
    } finally {
      setBusy(false);
    }
  };

  const handleLoadSlot = (slot: SavedColonySlotMeta) => {
    if (busy) return;
    if (onLoadSaveData(slot.payload)) {
      setStatusMsg(`Colonia "${slot.colonyName}" restaurada.`);
    } else {
      setStatusMsg('Archivo de guardado incompatible o dañado.');
    }
  };

  const handleDeleteSlot = async (slot: SavedColonySlotMeta) => {
    if (busy) return;
    setBusy(true);
    try {
      await deleteColonyFromOpfs(slot.slotId);
      const updated = await listColonySaves();
      setSaves(updated);
      setStatusMsg(`Ranura "${slot.colonyName}" eliminada.`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div
      className="fixed inset-0 z-40 flex items-center justify-center bg-black/65 px-4"
      role="dialog"
      aria-modal="true"
      aria-label="Juego en pausa"
    >
      <div className="engine-panel rounded-xl w-full max-w-md p-5 flex flex-col gap-3.5 max-h-[92dvh] overflow-y-auto">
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

        {/* Persistencia local en Origin Private File System (OPFS) */}
        <section
          data-testid="opfs-pause-panel"
          className="bg-[#111615] border border-[#2d3834] rounded-lg p-3 flex flex-col gap-2"
        >
          <div className="flex items-center justify-between text-xs font-semibold text-[#e5b869]">
            <span className="flex items-center gap-1.5">
              <HardDrive className="w-3.5 h-3.5" />
              Guardado local (OPFS)
            </span>
            <span className="font-mono-num text-[10px] text-[#8fa090]">
              {opfsReady ? `${saves.length} ranura${saves.length === 1 ? '' : 's'}` : 'No disponible'}
            </span>
          </div>

          {opfsReady ? (
            <>
              <div className="flex items-center gap-1.5">
                <input
                  type="text"
                  data-testid="opfs-slot-input"
                  aria-label="Nombre de ranura guardada"
                  value={slotName}
                  maxLength={32}
                  onChange={(e) => setSlotName(e.target.value)}
                  placeholder="Nombre del guardado..."
                  className="flex-1 min-w-0 bg-[#171e1c] border border-[#35423d] rounded px-2.5 py-1.5 text-xs text-[#f0eadb] focus:outline-none focus:border-[#e5b869]"
                />
                <button
                  type="button"
                  data-testid="btn-opfs-save"
                  disabled={busy}
                  onClick={() => void handleSaveOpfs()}
                  className="engine-btn rounded px-3 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer min-h-[34px] shrink-0"
                >
                  <Save className="w-3.5 h-3.5 text-[#8bc27a]" />
                  <span>Guardar</span>
                </button>
              </div>

              {statusMsg && (
                <p
                  data-testid="opfs-status-msg"
                  className="text-[11px] font-mono-num text-[#9ed08d]"
                >
                  {statusMsg}
                </p>
              )}

              {saves.length > 0 && (
                <div className="flex flex-col gap-1 max-h-32 overflow-y-auto pr-0.5">
                  {saves.map((s) => (
                    <div
                      key={s.slotId}
                      data-testid={`opfs-save-row-${s.slotId}`}
                      className="bg-[#161e1c] border border-[#2c3733] rounded px-2.5 py-1.5 flex items-center justify-between gap-2 text-[11px]"
                    >
                      <div className="min-w-0">
                        <div className="font-semibold text-[#f0eadb] truncate">{s.colonyName}</div>
                        <div className="font-mono-num text-[10px] text-[#92a292] truncate">
                          Ciclo {s.cycle} · {s.mapSizeLabel} · {formatSaveTimestampEs(s.savedAtMs)}
                        </div>
                      </div>
                      <div className="flex items-center gap-1 shrink-0">
                        <button
                          type="button"
                          data-testid={`btn-opfs-load-${s.slotId}`}
                          onClick={() => handleLoadSlot(s)}
                          aria-label={`Cargar colonia ${s.colonyName}`}
                          className="engine-btn rounded px-2 py-1 text-[11px] font-semibold flex items-center gap-1 cursor-pointer min-h-[28px]"
                        >
                          <FolderOpen className="w-3 h-3 text-[#e5b869]" />
                          <span>Cargar</span>
                        </button>
                        <button
                          type="button"
                          data-testid={`btn-opfs-delete-${s.slotId}`}
                          onClick={() => void handleDeleteSlot(s)}
                          aria-label={`Borrar guardado ${s.colonyName}`}
                          className="engine-btn rounded p-1 text-[#ea7a72] cursor-pointer min-h-[28px] min-w-[28px] flex items-center justify-center"
                        >
                          <Trash2 className="w-3.5 h-3.5" />
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </>
          ) : (
            <p className="text-[11px] text-[#8fa090]">
              Tu navegador actual no habilita Origin Private File System.
            </p>
          )}
        </section>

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
