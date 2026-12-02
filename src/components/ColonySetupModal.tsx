// ColonySetupModal.tsx — Pantalla de fundación de nueva colonia.
// Solicita al jugador el nombre de la colonia y el tamaño del mapa (Pequeño, Mediano, Grande o Coloso),
// generando automáticamente una semilla criptográficamente aleatoria al aceptar.

import { Check, Dices, Map, X } from 'lucide-react';
import { useState } from 'react';
import {
  MAP_SIZE_OPTIONS,
  MapSizeCode,
  pickRandomColonyName,
  sanitizeColonyName,
} from '../engine/gameState';

interface ColonySetupModalProps {
  initialName?: string;
  initialSize?: MapSizeCode;
  onConfirm: (colonyName: string, sizeCode: MapSizeCode) => void;
  onCancel: () => void;
}

export function ColonySetupModal({
  initialName,
  initialSize = 1,
  onConfirm,
  onCancel,
}: ColonySetupModalProps) {
  const [name, setName] = useState(() => initialName || pickRandomColonyName());
  const [sizeCode, setSizeCode] = useState<MapSizeCode>(initialSize);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    onConfirm(sanitizeColonyName(name, 'Valleverde'), sizeCode);
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-3 sm:p-5 overflow-y-auto"
      role="dialog"
      aria-modal="true"
      aria-label="Fundar nueva colonia"
    >
      <form
        onSubmit={handleSubmit}
        className="engine-panel rounded-xl w-full max-w-lg p-4 sm:p-6 flex flex-col gap-4 max-h-[94vh] overflow-y-auto"
      >
        <div className="flex items-center justify-between border-b border-[#34403b] pb-3">
          <div>
            <h2 className="font-display text-lg sm:text-xl font-bold text-[#f0eadb]">
              Fundar Nueva Colonia
            </h2>
            <p className="text-xs text-[#9fb09e]">
              Al aceptar se generará una semilla aleatoria única para tu isla.
            </p>
          </div>
          <button
            type="button"
            onClick={onCancel}
            aria-label="Cerrar configuración"
            className="engine-btn rounded p-2 cursor-pointer min-h-[36px] min-w-[36px] flex items-center justify-center"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Nombre de la colonia */}
        <div className="flex flex-col gap-1.5">
          <label htmlFor="colony-name-input" className="text-xs font-semibold text-[#c7cfc2]">
            Nombre de la colonia
          </label>
          <div className="flex items-center gap-2">
            <input
              id="colony-name-input"
              type="text"
              maxLength={28}
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="Ej. Valleverde"
              className="flex-1 min-w-0 bg-[#101514] border border-[#3a4742] rounded-lg px-3 py-2 text-sm text-[#f2ece0] focus:outline-none focus:border-[#c87f32]"
            />
            <button
              type="button"
              onClick={() => setName(pickRandomColonyName())}
              aria-label="Nombre aleatorio"
              title="Nombre aleatorio"
              className="engine-btn rounded-lg p-2.5 cursor-pointer min-h-[40px] min-w-[40px] flex items-center justify-center"
            >
              <Dices className="w-4 h-4 text-[#e5b869]" />
            </button>
          </div>
        </div>

        {/* Tamaño del mapa */}
        <div className="flex flex-col gap-2">
          <div className="flex items-center gap-1.5 text-xs font-semibold text-[#c7cfc2]">
            <Map className="w-3.5 h-3.5 text-[#8bc27a]" />
            <span>Tamaño del mapa</span>
          </div>
          <div className="grid grid-cols-2 gap-2">
            {MAP_SIZE_OPTIONS.map((opt) => {
              const selected = sizeCode === opt.code;
              return (
                <button
                  key={opt.id}
                  type="button"
                  data-map-size={opt.id}
                  onClick={() => setSizeCode(opt.code)}
                  className={`rounded-lg px-3 py-2.5 text-left border transition cursor-pointer ${
                    selected
                      ? 'bg-[#2a2417] border-[#e5b869] text-[#f4efe4]'
                      : 'bg-[#121716] border-[#303c37] text-[#b4c0b2] hover:border-[#4e6158]'
                  }`}
                >
                  <div className="flex items-center justify-between">
                    <span className="font-display text-sm font-bold">{opt.label}</span>
                    {selected && <Check className="w-3.5 h-3.5 text-[#e5b869]" />}
                  </div>
                  <div className="text-[11px] font-mono-num text-[#94a695] mt-0.5">
                    {opt.description}
                  </div>
                </button>
              );
            })}
          </div>
        </div>

        <div className="flex items-center justify-end gap-2 pt-2 border-t border-[#34403b]">
          <button
            type="button"
            onClick={onCancel}
            className="engine-btn rounded-lg px-4 py-2.5 text-xs sm:text-sm font-semibold cursor-pointer min-h-[42px]"
          >
            Cancelar
          </button>
          <button
            type="submit"
            data-confirm-colony="true"
            className="engine-btn-primary rounded-lg px-5 py-2.5 text-xs sm:text-sm flex items-center gap-2 cursor-pointer min-h-[42px] whitespace-nowrap"
          >
            <Check className="w-4 h-4" />
            Aceptar y Fundar
          </button>
        </div>
      </form>
    </div>
  );
}
