// FocusTreeModal.tsx — Modal del Árbol de Enfoque autónomo y criterio de elección del Líder.
// Permite alternar si el líder se elige por Fuerza, Carisma o Resistencia y seguir/dirigir nodos.

import { CheckCircle2, Lock, Sparkles, X } from 'lucide-react';
import {
  ColonyLeaderHud,
  FocusTreeHud,
  LEADER_CRITERIA,
  LeaderCriterionCode,
} from '../engine/gameState';
import { IconCrown, IconFocus } from './GameIcons';

interface FocusTreeModalProps {
  leader: ColonyLeaderHud;
  focusTree: FocusTreeHud;
  onSelectCriterion: (code: LeaderCriterionCode) => void;
  onSelectFocusNode: (nodeId: number) => void;
  onToggleAuto: () => void;
  onClose: () => void;
}

/** Muestra la jerarquía de liderazgo de la colonia y los 6 nodos de progreso del Árbol de Enfoque. */
export function FocusTreeModal({
  leader,
  focusTree,
  onSelectCriterion,
  onSelectFocusNode,
  onToggleAuto,
  onClose,
}: FocusTreeModalProps) {
  const activeNode = focusTree.nodes.find((n) => n.id === focusTree.activeNodeId) ?? null;
  const pct =
    activeNode && activeNode.cost > 0
      ? Math.min(100, Math.round((focusTree.progress / activeNode.cost) * 100))
      : 0;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-3 sm:p-6"
      role="dialog"
      aria-modal="true"
      aria-label="Árbol de Enfoque y Liderazgo"
      data-testid="focus-tree-modal"
    >
      <div className="engine-panel rounded-xl w-full max-w-3xl max-h-[90vh] flex flex-col overflow-hidden">
        <div className="flex items-center justify-between gap-2 px-4 py-3 border-b border-[#34403b]">
          <div className="flex items-center gap-2.5 min-w-0">
            <IconFocus />
            <div className="min-w-0">
              <h2 className="font-display text-base sm:text-lg font-bold text-[#f0eadb] truncate">
                Árbol de Enfoque y Liderazgo
              </h2>
              <p className="text-[11px] text-[#9fb09e] truncate">
                El líder entrega personalmente las órdenes a cada colono mientras progresan los enfoques
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Cerrar árbol de enfoque"
            className="engine-btn rounded p-2 cursor-pointer min-h-[36px] min-w-[36px] flex items-center justify-center"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="flex-1 overflow-y-auto p-4 flex flex-col gap-4 bg-[#101414]">
          {/* Bloque de Liderazgo */}
          <section className="bg-[#151c1a] border border-[#32403b] rounded-lg p-3 flex flex-col gap-2.5">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <IconCrown />
                <div>
                  <div className="text-xs font-bold text-[#f5da88]" data-testid="modal-leader-name">
                    Líder actual: {leader.name}
                  </div>
                  <div className="text-[11px] text-[#b4c4b2] font-mono-num">
                    Criterio: {leader.criterionLabel} ({leader.statValue}) · Órdenes entregadas:{' '}
                    {leader.ordersRelayed}
                  </div>
                </div>
              </div>
              <span className="text-[11px] font-mono-num text-[#d8caa4] bg-[#1e2724] border border-[#3a4943] rounded px-2 py-0.5">
                XP Enfoque: {focusTree.totalXp}
              </span>
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-3 gap-2">
              {LEADER_CRITERIA.map((opt) => {
                const active = leader.criterion === opt.code;
                return (
                  <button
                    key={opt.code}
                    type="button"
                    data-testid={`leader-criterion-${opt.code}`}
                    onClick={() => onSelectCriterion(opt.code)}
                    aria-pressed={active}
                    className={`rounded-lg p-2 text-left border transition cursor-pointer ${
                      active
                        ? 'bg-[#2c3322] border-[#f0c351] text-[#faf2d8]'
                        : 'bg-[#121716] border-[#2d3834] text-[#b8c4b4] hover:border-[#5f7268]'
                    }`}
                  >
                    <div className="flex items-center justify-between text-xs font-bold">
                      <span>{opt.label}</span>
                      <span className="font-mono-num text-[10px] text-[#e5b869]">
                        {opt.statLabel}
                      </span>
                    </div>
                    <p className="text-[11px] text-[#9fb09e] mt-0.5 leading-snug">
                      {opt.description}
                    </p>
                  </button>
                );
              })}
            </div>
          </section>

          {/* Barra de Enfoque Activo y modo automático */}
          <section className="bg-[#151c1a] border border-[#32403b] rounded-lg p-3 flex flex-col gap-2">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="text-xs font-semibold text-[#f0eadb]">
                {activeNode
                  ? `Enfoque activo: ${activeNode.name} (${Math.floor(focusTree.progress)}/${Math.round(activeNode.cost)} XP)`
                  : 'Todos los enfoques disponibles completados o sin selección'}
              </div>
              <button
                type="button"
                data-testid="btn-toggle-focus-auto"
                onClick={onToggleAuto}
                aria-pressed={focusTree.autoEnabled}
                className={`rounded px-2.5 py-1 text-xs font-semibold border transition cursor-pointer inline-flex items-center gap-1.5 ${
                  focusTree.autoEnabled
                    ? 'bg-[#2a382e] border-[#8bc27a] text-[#e9f2e4]'
                    : 'engine-btn'
                }`}
              >
                <Sparkles className="w-3.5 h-3.5 text-[#e5b869]" />
                <span>Elección automática: {focusTree.autoEnabled ? 'Activa' : 'Pausada'}</span>
              </button>
            </div>

            {activeNode && (
              <div className="w-full h-2 bg-[#0c100f] rounded-full overflow-hidden border border-[#28332f]">
                <div
                  className="h-full bg-[#e5b869] transition-all"
                  style={{ width: `${pct}%` }}
                />
              </div>
            )}
          </section>

          {/* Grid de los 6 nodos del Árbol de Enfoque */}
          <section className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
            {focusTree.nodes.map((node) => {
              const prereqNode =
                node.prereq !== null ? focusTree.nodes.find((n) => n.id === node.prereq) : null;
              return (
                <button
                  key={node.id}
                  type="button"
                  data-testid={`focus-node-${node.id}`}
                  disabled={!node.available && !node.active}
                  onClick={() => {
                    if (node.available) onSelectFocusNode(node.id);
                  }}
                  className={`rounded-lg p-3 text-left border transition flex flex-col gap-1.5 ${
                    node.unlocked
                      ? 'bg-[#1c2b20] border-[#8bc27a]/80 text-[#eaf3e6]'
                      : node.active
                        ? 'bg-[#2b271a] border-[#e5b869] text-[#faf2dc]'
                        : node.available
                          ? 'bg-[#151c1a] border-[#42544d] text-[#dde4d8] hover:border-[#e5b869] cursor-pointer'
                          : 'bg-[#111615] border-[#242e2a] text-[#77857a] cursor-not-allowed'
                  }`}
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-xs font-bold flex items-center gap-1.5">
                      {node.unlocked ? (
                        <CheckCircle2 className="w-4 h-4 text-[#8bc27a] shrink-0" />
                      ) : !node.available && !node.active ? (
                        <Lock className="w-3.5 h-3.5 text-[#758278] shrink-0" />
                      ) : (
                        <Sparkles className="w-3.5 h-3.5 text-[#e5b869] shrink-0" />
                      )}
                      {node.name}
                    </span>
                    <span className="font-mono-num text-[10px] px-1.5 py-0.5 rounded bg-[#0e1312] border border-[#2c3833] text-[#e5b869]">
                      {node.unlocked
                        ? 'Activo'
                        : node.active
                          ? 'En curso'
                          : `${Math.round(node.cost)} XP`}
                    </span>
                  </div>
                  <p className="text-[11px] leading-snug opacity-90">{node.desc}</p>
                  {prereqNode && !node.unlocked && (
                    <span className="text-[10px] font-mono-num text-[#98a898]">
                      Requiere: {prereqNode.name}
                    </span>
                  )}
                </button>
              );
            })}
          </section>
        </div>
      </div>
    </div>
  );
}
