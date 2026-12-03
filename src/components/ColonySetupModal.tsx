// ColonySetupModal.tsx — Pantalla de fundación de nueva colonia.
// Permite elegir nombre, tamaño de mapa, una guía opcional de terreno/bioma y visualizar
// en tiempo real la vista previa .PNG exacta generada desde Rust WASM antes de empezar.

import { Check, Compass, Dices, Map, RefreshCw, X } from 'lucide-react';
import { useEffect, useState } from 'react';
import {
  BIOME_GUIDE_OPTIONS,
  BiomeGuideCode,
  MAP_SIZE_OPTIONS,
  MapSizeCode,
  generateCryptoRandomSeed,
  pickRandomColonyName,
  sanitizeColonyName,
} from '../engine/gameState';

interface ColonySetupModalProps {
  initialName?: string;
  initialSize?: MapSizeCode;
  getPreviewPng: (seed: number, sizeCode: MapSizeCode, biomeGuide: BiomeGuideCode) => Uint8Array;
  onConfirm: (
    colonyName: string,
    sizeCode: MapSizeCode,
    biomeGuide: BiomeGuideCode,
    seed: number
  ) => void;
  onCancel: () => void;
}

export function ColonySetupModal({
  initialName,
  initialSize = 1,
  getPreviewPng,
  onConfirm,
  onCancel,
}: ColonySetupModalProps) {
  const [name, setName] = useState(() => initialName || pickRandomColonyName());
  const [sizeCode, setSizeCode] = useState<MapSizeCode>(initialSize);
  const [biomeGuide, setBiomeGuide] = useState<BiomeGuideCode>(0);
  const [previewSeed, setPreviewSeed] = useState<number>(() => generateCryptoRandomSeed());
  const [previewUrl, setPreviewUrl] = useState<string>('');

  useEffect(() => {
    const bytes = getPreviewPng(previewSeed, sizeCode, biomeGuide);
    const blob = new Blob([new Uint8Array(bytes)], { type: 'image/png' });
    const url = URL.createObjectURL(blob);
    setPreviewUrl(url);
    return () => {
      URL.revokeObjectURL(url);
    };
  }, [previewSeed, sizeCode, biomeGuide, getPreviewPng]);

  const activeGuide =
    BIOME_GUIDE_OPTIONS.find((opt) => opt.code === biomeGuide) ?? BIOME_GUIDE_OPTIONS[0];

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    onConfirm(sanitizeColonyName(name, 'Valleverde'), sizeCode, biomeGuide, previewSeed);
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
        className="engine-panel rounded-xl w-full max-w-3xl p-4 sm:p-6 flex flex-col gap-4 max-h-[94vh] overflow-y-auto"
      >
        <div className="flex items-center justify-between border-b border-[#34403b] pb-3">
          <div>
            <h2 className="font-display text-lg sm:text-xl font-bold text-[#f0eadb]">
              Fundar Nueva Colonia
            </h2>
            <p className="text-xs text-[#9fb09e]">
              Cada semilla genera relieve único con mar, lagos interiores y biomas orgánicos.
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

        <div className="grid grid-cols-1 md:grid-cols-[1.25fr_0.95fr] gap-4 items-start">
          <div className="flex flex-col gap-3.5">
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
            <div className="flex flex-col gap-1.5">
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
                      className={`rounded-lg px-3 py-2 text-left border transition cursor-pointer ${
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

            {/* Guía opcional del terreno / bioma */}
            <div className="flex flex-col gap-1.5">
              <div className="flex items-center justify-between gap-2 text-xs">
                <span className="flex items-center gap-1.5 font-semibold text-[#c7cfc2]">
                  <Compass className="w-3.5 h-3.5 text-[#e5b869]" />
                  <span>Guía del terreno (opcional)</span>
                </span>
                <span className="text-[11px] text-[#98a898] truncate">{activeGuide.description}</span>
              </div>
              <div className="grid grid-cols-2 sm:grid-cols-3 gap-1.5" data-testid="biome-guide-picker">
                {BIOME_GUIDE_OPTIONS.map((opt) => {
                  const selected = biomeGuide === opt.code;
                  return (
                    <button
                      key={opt.id}
                      type="button"
                      data-testid={`biome-guide-${opt.id}`}
                      aria-pressed={selected}
                      onClick={() => setBiomeGuide(opt.code)}
                      title={opt.description}
                      className={`rounded-lg px-2.5 py-1.5 text-left text-xs font-semibold border transition cursor-pointer flex items-center justify-between gap-1 ${
                        selected
                          ? 'bg-[#213227] border-[#8bc27a] text-[#eff5ec]'
                          : 'bg-[#121716] border-[#303c37] text-[#b4c0b2] hover:border-[#4e6158]'
                      }`}
                    >
                      <span className="truncate">{opt.label}</span>
                      {selected && <Check className="w-3 h-3 text-[#8bc27a] shrink-0" />}
                    </button>
                  );
                })}
              </div>
            </div>
          </div>

          {/* Vista previa en tiempo real del mundo generado por la semilla */}
          <div className="bg-[#101514] border border-[#303c37] rounded-xl p-3 flex flex-col gap-2.5">
            <div className="flex items-center justify-between gap-2">
              <div className="min-w-0">
                <div className="text-xs font-bold text-[#f0eadb]">Vista previa de la isla</div>
                <div
                  data-testid="setup-preview-seed"
                  className="text-[11px] font-mono-num text-[#e5b869] truncate"
                >
                  Semilla #{previewSeed} · {activeGuide.label}
                </div>
              </div>
              <button
                type="button"
                data-testid="reroll-seed-btn"
                onClick={() => setPreviewSeed(generateCryptoRandomSeed())}
                title="Generar otra semilla aleatoria"
                aria-label="Cambiar semilla de previsualización"
                className="engine-btn rounded-lg px-2.5 py-1.5 text-xs font-semibold flex items-center gap-1.5 cursor-pointer shrink-0"
              >
                <RefreshCw className="w-3.5 h-3.5 text-[#8bc27a]" />
                <span>Nueva</span>
              </button>
            </div>

            <div className="w-full aspect-square bg-[#0b1012] border border-[#2a3632] rounded-lg flex items-center justify-center overflow-hidden p-1.5">
              {previewUrl ? (
                <img
                  src={previewUrl}
                  data-testid="world-preview-img"
                  alt={`Vista previa procedural de la semilla ${previewSeed}`}
                  className="w-full h-full object-contain pixel-canvas rounded"
                />
              ) : (
                <span className="text-xs text-[#8d9c8e]">Generando mapa...</span>
              )}
            </div>

            <div className="grid grid-cols-2 gap-x-2 gap-y-1 text-[10px] font-mono-num text-[#9fb09e]">
              <span className="flex items-center gap-1.5">
                <span className="w-2.5 h-2.5 rounded-sm bg-[#1e4a6d] inline-block shrink-0" />
                Mar y costas
              </span>
              <span className="flex items-center gap-1.5">
                <span className="w-2.5 h-2.5 rounded-sm bg-[#3f7ba4] inline-block shrink-0" />
                Lagos dulces
              </span>
              <span className="flex items-center gap-1.5">
                <span className="w-2.5 h-2.5 rounded-sm bg-[#727a7f] inline-block shrink-0" />
                Roca, piedra y carbón
              </span>
              <span className="flex items-center gap-1.5">
                <span className="w-2.5 h-2.5 rounded-sm bg-[#f0c351] inline-block shrink-0" />
                Refugio inicial
              </span>
            </div>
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
