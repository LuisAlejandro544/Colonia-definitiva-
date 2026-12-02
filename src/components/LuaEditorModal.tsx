// LuaEditorModal.tsx — Editor en vivo para la máquina virtual Lua 5.5.1 dentro de WebAssembly.

import { Play, X } from 'lucide-react';
import { useState } from 'react';
import { LUA_PRESETS } from '../engine/luaPresets';

interface LuaEditorModalProps {
  luaVersion: string;
  initialSource: string;
  logs: string[];
  runtimeError: string | null;
  onApplyScript: (source: string) => string;
  onClose: () => void;
}

export function LuaEditorModal({
  luaVersion,
  initialSource,
  logs,
  runtimeError,
  onApplyScript,
  onClose,
}: LuaEditorModalProps) {
  const [source, setSource] = useState(initialSource);
  const [statusMsg, setStatusMsg] = useState<string | null>(runtimeError);

  const handleRun = () => {
    const res = onApplyScript(source);
    if (res === 'OK') {
      setStatusMsg('Script compilado y activo en Lua 5.5.1');
    } else {
      setStatusMsg(`Error: ${res}`);
    }
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-3 sm:p-6"
      role="dialog"
      aria-modal="true"
      aria-label="Editor de comportamiento Lua 5.5.1"
    >
      <div className="engine-panel rounded-xl w-full max-w-4xl max-h-[92vh] flex flex-col overflow-hidden">
        <div className="flex flex-wrap items-center justify-between gap-2 px-4 py-3 border-b border-[#34403b]">
          <div>
            <h2 className="font-display text-lg font-bold text-[#f0eadb]">
              Inteligencia de Colonia · {luaVersion}
            </h2>
            <p className="text-xs text-[#96a697]">
              Ejecutado directamente dentro de Rust WebAssembly sin salir del navegador.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={handleRun}
              className="engine-btn-primary rounded px-3.5 py-2 text-xs flex items-center gap-1.5 cursor-pointer min-h-[38px] whitespace-nowrap"
            >
              <Play className="w-3.5 h-3.5 fill-current" />
              Aplicar Script Lua
            </button>
            <button
              type="button"
              onClick={onClose}
              aria-label="Cerrar editor Lua"
              className="engine-btn rounded p-2 cursor-pointer min-h-[38px] min-w-[38px] flex items-center justify-center"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Plantillas rápidas */}
        <div className="px-4 py-2 bg-[#131817] border-b border-[#2b3632] flex flex-wrap items-center gap-2">
          <span className="text-xs text-[#91a192]">Plantillas:</span>
          {LUA_PRESETS.map((preset) => (
            <button
              key={preset.id}
              type="button"
              onClick={() => {
                setSource(preset.code);
                const res = onApplyScript(preset.code);
                setStatusMsg(res === 'OK' ? `Plantilla "${preset.label}" activa` : `Error: ${res}`);
              }}
              className="engine-btn rounded px-2.5 py-1 text-xs font-medium cursor-pointer whitespace-nowrap"
            >
              {preset.label}
            </button>
          ))}
        </div>

        {/* Editor y salida */}
        <div className="flex-1 grid grid-cols-1 md:grid-cols-3 min-h-0 overflow-hidden">
          <textarea
            value={source}
            onChange={(e) => setSource(e.target.value)}
            spellCheck={false}
            aria-label="Código fuente Lua 5.5.1"
            className="md:col-span-2 w-full h-64 md:h-96 bg-[#0d1111] text-[#dce4d6] font-mono-num text-xs leading-relaxed p-3.5 resize-none focus:outline-none border-b md:border-b-0 md:border-r border-[#2b3632]"
          />

          <div className="bg-[#111615] p-3.5 flex flex-col gap-2.5 overflow-y-auto max-h-48 md:max-h-96">
            <div className="text-xs font-semibold text-[#b8c4b4]">Registro Lua 5.5.1</div>
            {statusMsg && (
              <div
                className={`text-xs font-mono-num rounded p-2 border ${
                  statusMsg.startsWith('Error')
                    ? 'bg-rose-950/60 border-rose-700/60 text-rose-200'
                    : 'bg-emerald-950/50 border-emerald-700/50 text-emerald-200'
                }`}
              >
                {statusMsg}
              </div>
            )}
            <div className="flex flex-col gap-1 text-xs font-mono-num text-[#98a89a]">
              {logs.length === 0 ? (
                <span>Sin mensajes recientes.</span>
              ) : (
                logs.map((line, idx) => (
                  <div key={`${idx}-${line}`} className="border-b border-[#222b28] pb-1">
                    {line}
                  </div>
                ))
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
