// ColonistInspector.tsx — Inspector cerrable del colono seleccionado con energía, herramienta y profesiones XP.

import { ChevronRight, Hammer, X } from 'lucide-react';
import {
  ALL_PROFESSIONS,
  SelectedColonistHud,
  canToggleProfession,
  formatColonistStatSummary,
} from '../../engine/gameState';
import { IconColonist, IconCrown } from '../GameIcons';

interface ColonistInspectorProps {
  colonist: SelectedColonistHud;
  onCycleColonist: () => void;
  onCloseInspector: () => void;
  onToggleProfession: (colonistId: number, profCode: number) => void;
}

/** Muestra el estado autónomo de un colono, sus 5 atributos reales y hasta 5 de las 8 profesiones. */
export function ColonistInspector({
  colonist,
  onCycleColonist,
  onCloseInspector,
  onToggleProfession,
}: ColonistInspectorProps) {
  const statItems = [
    { key: 'strength', label: 'Fuerza', val: colonist.stats.strength, color: '#d87d4a', tip: 'Velocidad física y capacidad de carga' },
    { key: 'speed', label: 'Velocidad', val: colonist.stats.speed, color: '#6cb99b', tip: 'Rapidez al caminar y acarrear' },
    { key: 'dexterity', label: 'Destreza', val: colonist.stats.dexterity, color: '#e5b869', tip: 'Precisión en carpintería y cultivo' },
    { key: 'endurance', label: 'Resistencia', val: colonist.stats.endurance, color: '#8bc27a', tip: 'Menor gasto energético y sueño rápido' },
    { key: 'charisma', label: 'Carisma', val: colonist.stats.charisma, color: '#d996c2', tip: 'Aura de moral (+trabajo a cercanos)' },
  ];

  return (
    <div
      data-testid="colonist-inspector"
      className="flex flex-col gap-2 pb-2 border-b border-[#35423d]"
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex items-center gap-2 min-w-0">
          <IconColonist />
          <div className="min-w-0">
            <div className="flex flex-wrap items-center gap-1.5 text-xs font-bold text-[#f0eadb] truncate">
              <span>{colonist.name}</span>
              {colonist.isLeader && (
                <span className="inline-flex items-center gap-1 px-1.5 py-0.5 rounded bg-[#2d2616] border border-[#f0c351]/70 text-[#f5da88] text-[10px]">
                  <IconCrown />
                  Líder
                </span>
              )}
              <span className="text-[#91a192] font-normal">· {colonist.role}</span>
            </div>
            <div className="text-[11px] text-[#a8c28c] font-mono-num truncate">
              {colonist.task} · Energía {Math.round(colonist.energy * 100)}%
              <span
                data-testid="colonist-hydration"
                className={`ml-1.5 ${
                  colonist.hydration < 0.18
                    ? 'text-[#ea7a72] font-semibold'
                    : colonist.hydration < 0.36
                      ? 'text-[#e5b869] font-semibold'
                      : 'text-[#67c4d6]'
                }`}
              >
                · Hidratación {Math.round((colonist.hydration ?? 1) * 100)}%
              </span>
              {colonist.awaitingOrder && (
                <span className="ml-1.5 text-[#f0c351]">· Esperando orden del líder</span>
              )}
            </div>
            <div className="flex flex-wrap items-center gap-x-2 text-[10px] text-[#d8caa4] font-mono-num">
              <span className="inline-flex items-center gap-1">
                <Hammer className="w-3 h-3 text-[#e5b869]" />
                {colonist.tool}
              </span>
              {colonist.carryingLabel && (
                <span className="text-[#8bc27a]">
                  En mano: {colonist.carryingLabel} ({colonist.carrying})
                </span>
              )}
            </div>
          </div>
        </div>

        <div className="flex items-center gap-1 shrink-0">
          <button
            type="button"
            onClick={onCycleColonist}
            aria-label="Inspeccionar siguiente colono"
            title="Inspeccionar siguiente colono"
            className="engine-btn rounded p-1.5 cursor-pointer min-h-[30px] min-w-[30px] flex items-center justify-center"
          >
            <ChevronRight className="w-4 h-4" />
          </button>
          <button
            type="button"
            onClick={onCloseInspector}
            aria-label="Cerrar menú de colono"
            title="Cerrar menú de colono"
            className="engine-btn rounded p-1.5 cursor-pointer min-h-[30px] min-w-[30px] flex items-center justify-center"
          >
            <X className="w-4 h-4" />
          </button>
        </div>
      </div>

      {/* Estadísticas individuales con impacto real en el juego */}
      <div
        data-testid="colonist-stats-grid"
        className="flex flex-col gap-1 bg-[#111615] border border-[#2a3531] rounded p-1.5"
      >
        <div className="flex flex-wrap items-center justify-between gap-1 text-[10px] font-mono-num text-[#9fb09e]">
          <span className="font-semibold text-[#e5b869]">Atributos (3–10)</span>
          <span>{formatColonistStatSummary(colonist.stats)}</span>
        </div>
        <div className="grid grid-cols-5 gap-1">
          {statItems.map((st) => (
            <div
              key={st.key}
              title={st.tip}
              className="bg-[#161d1b] border border-[#2b3632] rounded px-1.5 py-1 flex flex-col gap-0.5"
            >
              <div className="flex items-center justify-between text-[10px] font-mono-num leading-none gap-1">
                <span className="text-[#b8c4b4] truncate">
                  <span className="sm:hidden">{st.label.slice(0, 3)}.</span>
                  <span className="hidden sm:inline">{st.label}</span>
                </span>
                <span className="text-[#f0eadb] font-bold shrink-0">{st.val}</span>
              </div>
              <div className="w-full h-1 bg-[#0e1211] rounded-full overflow-hidden">
                <div
                  className="h-full transition-all"
                  style={{ width: `${st.val * 10}%`, backgroundColor: st.color }}
                />
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* Profesiones asignadas (máximo 5) con nivel y puntos XP */}
      <div className="flex flex-col gap-1.5">
        <div className="flex items-center justify-between text-[10px] font-mono-num text-[#98a898]">
          <span>
            Profesiones ({colonist.professions.length}/{colonist.maxProfessions} máx.)
          </span>
          <span>Sube puntos trabajando</span>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-1">
          {colonist.professions.map((prof) => {
            const pct = Math.min(100, Math.round((prof.xp / Math.max(1, prof.xpToNext)) * 100));
            return (
              <div
                key={prof.code}
                className="bg-[#121716] border border-[#2d3834] rounded px-2 py-1 flex flex-col gap-0.5"
              >
                <div className="flex items-center justify-between text-[10px] font-mono-num">
                  <span className="text-[#ede7d8] font-semibold">{prof.name}</span>
                  <span className="text-[#e5b869]">
                    Nv.{prof.level} · {prof.xp}/{prof.xpToNext}
                  </span>
                </div>
                <div className="w-full h-1 bg-[#1e2624] rounded-full overflow-hidden">
                  <div
                    className="h-full bg-[#8bc27a] transition-all"
                    style={{ width: `${pct}%` }}
                  />
                </div>
              </div>
            );
          })}
        </div>

        {/* Selector compacto de las 8 profesiones (tope 5 por colono) */}
        <div className="flex flex-wrap gap-1 pt-0.5">
          {ALL_PROFESSIONS.map((def) => {
            const active = colonist.professions.some((p) => p.code === def.code);
            const allowed = canToggleProfession(
              colonist.professions.length,
              active,
              colonist.maxProfessions
            );
            return (
              <button
                key={def.code}
                type="button"
                disabled={!allowed}
                onClick={() => onToggleProfession(colonist.id, def.code)}
                aria-pressed={active}
                title={
                  active
                    ? `Quitar profesión ${def.label}`
                    : allowed
                      ? `Asignar profesión ${def.label}`
                      : 'Máximo 5 profesiones por colono'
                }
                className={`rounded px-1.5 py-0.5 text-[10px] font-medium border transition ${
                  active
                    ? 'bg-[#2a382e] border-[#8bc27a] text-[#e8f0e4] cursor-pointer'
                    : allowed
                      ? 'bg-[#151b1a] border-[#303c37] text-[#96a496] hover:border-[#62756a] cursor-pointer'
                      : 'bg-[#111514] border-[#232b28] text-[#55615a] cursor-not-allowed'
                }`}
              >
                {active ? '✓ ' : '+ '}
                {def.label}
              </button>
            );
          })}
        </div>
      </div>
    </div>
  );
}
