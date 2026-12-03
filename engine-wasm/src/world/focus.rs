// world/focus.rs — Árbol de Enfoque autónomo de la colonia, elección dinámica del Líder
// (por Fuerza, Carisma o Resistencia) y sistema de entrega personal de órdenes.

use super::World;

/// Criterio bajo el cual la colonia elige a su Líder activo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LeaderCriterion {
    Strongest = 0,   // Más Fuerte
    Charismatic = 1, // Más Carismático
    Enduring = 2,    // Más Resistente
}

impl LeaderCriterion {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => LeaderCriterion::Charismatic,
            2 => LeaderCriterion::Enduring,
            _ => LeaderCriterion::Strongest,
        }
    }

    pub fn label_es(self) -> &'static str {
        match self {
            LeaderCriterion::Strongest => "Más Fuerte",
            LeaderCriterion::Charismatic => "Más Carismático",
            LeaderCriterion::Enduring => "Más Resistente",
        }
    }
}

/// Definición estática de un nodo del Árbol de Enfoque de la colonia.
#[derive(Clone, Copy, Debug)]
pub struct FocusNodeDef {
    pub id: u8,
    pub name: &'static str,
    pub desc: &'static str,
    pub cost: f32,
    pub prereq: Option<u8>,
}

/// 6 nodos progresivos del Árbol de Enfoque con desbloqueo automático o dirigido.
pub const FOCUS_NODES: [FocusNodeDef; 6] = [
    FocusNodeDef {
        id: 0,
        name: "Voto del Líder",
        desc: "+10% velocidad de trabajo y coordinación inicial de órdenes.",
        cost: 15.0,
        prereq: None,
    },
    FocusNodeDef {
        id: 1,
        name: "Voz de Mando",
        desc: "+15% velocidad del líder al transmitir órdenes y +4% moral extra.",
        cost: 30.0,
        prereq: Some(0),
    },
    FocusNodeDef {
        id: 2,
        name: "Semillero Comunal",
        desc: "+1 saco adicional de semillas al cosechar papas o zanahorias.",
        cost: 30.0,
        prereq: Some(0),
    },
    FocusNodeDef {
        id: 3,
        name: "Marcha Coordinada",
        desc: "+12% velocidad de caminata y acarreo en toda la colonia.",
        cost: 50.0,
        prereq: Some(1),
    },
    FocusNodeDef {
        id: 4,
        name: "Ensamble Maestro",
        desc: "+20% velocidad en mesa del carpintero y construcción.",
        cost: 55.0,
        prereq: Some(1),
    },
    FocusNodeDef {
        id: 5,
        name: "Cosecha Fértil",
        desc: "+25% velocidad de crecimiento y cosecha agrícola.",
        cost: 55.0,
        prereq: Some(2),
    },
];

/// Estado persistente del Árbol de Enfoque de la colonia.
#[derive(Clone, Debug)]
pub struct FocusTreeState {
    pub unlocked_mask: u8,
    pub active_node: Option<u8>,
    pub progress: f32,
    pub total_xp: u32,
    pub auto_enabled: bool,
    pub orders_relayed: u32,
}

impl FocusTreeState {
    pub fn new_default() -> Self {
        Self {
            unlocked_mask: 0,
            active_node: Some(0),
            progress: 0.0,
            total_xp: 0,
            auto_enabled: true,
            orders_relayed: 0,
        }
    }

    pub fn is_unlocked(&self, node_id: u8) -> bool {
        node_id < 6 && (self.unlocked_mask & (1u8 << node_id)) != 0
    }

    pub fn can_select(&self, node_id: u8) -> bool {
        let Some(def) = FOCUS_NODES.get(node_id as usize) else {
            return false;
        };
        if self.is_unlocked(node_id) {
            return false;
        }
        match def.prereq {
            Some(pre) => self.is_unlocked(pre),
            None => true,
        }
    }

    /// Selecciona automáticamente el siguiente enfoque disponible en orden de prioridad.
    pub fn pick_auto_next(&mut self) {
        if !self.auto_enabled {
            self.active_node = None;
            return;
        }
        for def in &FOCUS_NODES {
            if self.can_select(def.id) {
                self.active_node = Some(def.id);
                return;
            }
        }
        self.active_node = None;
    }

    /// Añade experiencia al nodo activo y desbloquea automáticamente al completar su coste.
    pub fn add_xp(&mut self, amount: f32) -> Option<u8> {
        if amount <= 0.0 {
            return None;
        }
        self.total_xp = self.total_xp.saturating_add(amount.round().max(1.0) as u32);

        if self.active_node.is_none() && self.auto_enabled {
            self.pick_auto_next();
        }
        let Some(nid) = self.active_node else {
            return None;
        };
        let Some(def) = FOCUS_NODES.get(nid as usize) else {
            self.active_node = None;
            return None;
        };
        self.progress += amount;
        if self.progress >= def.cost {
            self.progress -= def.cost;
            self.unlocked_mask |= 1u8 << nid;
            self.active_node = None;
            if self.auto_enabled {
                self.pick_auto_next();
            }
            return Some(nid);
        }
        None
    }

    pub fn work_speed_mult(&self) -> f32 {
        if self.is_unlocked(0) {
            1.10
        } else {
            1.0
        }
    }

    pub fn relay_speed_mult(&self) -> f32 {
        if self.is_unlocked(1) {
            1.15
        } else {
            1.0
        }
    }

    pub fn extra_morale_bonus(&self) -> f32 {
        if self.is_unlocked(1) {
            0.04
        } else {
            0.0
        }
    }

    pub fn bonus_seed_drop(&self) -> i32 {
        if self.is_unlocked(2) {
            1
        } else {
            0
        }
    }

    pub fn move_speed_mult(&self) -> f32 {
        if self.is_unlocked(3) {
            1.12
        } else {
            1.0
        }
    }

    pub fn craft_build_mult(&self) -> f32 {
        if self.is_unlocked(4) {
            1.20
        } else {
            1.0
        }
    }

    pub fn farm_speed_mult(&self) -> f32 {
        if self.is_unlocked(5) {
            1.25
        } else {
            1.0
        }
    }
}

impl World {
    /// Elige al Líder de la colonia evaluando las estadísticas reales según el criterio activo.
    pub fn elect_leader(&mut self) {
        let mut best_id: Option<u32> = None;
        let mut best_score: i32 = i32::MIN;
        for c in &self.colonists {
            let score = match self.leader_criterion {
                LeaderCriterion::Strongest => {
                    c.stats.strength as i32 * 100
                        + c.stats.endurance as i32 * 10
                        + c.stats.speed as i32
                }
                LeaderCriterion::Charismatic => {
                    c.stats.charisma as i32 * 100
                        + c.stats.dexterity as i32 * 10
                        + c.stats.strength as i32
                }
                LeaderCriterion::Enduring => {
                    c.stats.endurance as i32 * 100
                        + c.stats.strength as i32 * 10
                        + c.stats.speed as i32
                }
            };
            if score > best_score || (score == best_score && best_id.map_or(true, |bid| c.id < bid))
            {
                best_score = score;
                best_id = Some(c.id);
            }
        }
        self.leader_id = best_id;
        for col in &mut self.colonists {
            if Some(col.id) == self.leader_id {
                col.order_confirmed = true;
                col.order_wait_timer = 0.0;
            } else if col.intent == super::types::ColonistIntent::RelayOrder {
                col.intent = super::types::ColonistIntent::Idle;
                col.target_colonist_id = None;
            }
        }
    }

    /// Cambia el criterio de liderazgo y re-elige inmediatamente al líder correspondiente.
    pub fn set_leader_criterion(&mut self, code: u8) -> bool {
        let crit = LeaderCriterion::from_u8(code);
        self.leader_criterion = crit;
        self.elect_leader();
        true
    }

    /// Selecciona manualmente el nodo de enfoque objetivo si cumple prerrequisitos.
    pub fn set_focus_target(&mut self, node_id: u8) -> bool {
        if !self.focus_tree.can_select(node_id) {
            return false;
        }
        self.focus_tree.active_node = Some(node_id);
        true
    }

    /// Activa o pausa la elección automática del próximo nodo en el Árbol de Enfoque.
    pub fn toggle_focus_auto(&mut self) -> bool {
        self.focus_tree.auto_enabled = !self.focus_tree.auto_enabled;
        if self.focus_tree.auto_enabled && self.focus_tree.active_node.is_none() {
            self.focus_tree.pick_auto_next();
        }
        self.focus_tree.auto_enabled
    }

    /// Aplica XP al Árbol de Enfoque y emite destellos dorados sobre el líder al desbloquear.
    pub fn grant_focus_xp(&mut self, amount: f32) -> Option<u8> {
        let unlocked = self.focus_tree.add_xp(amount);
        if unlocked.is_some() {
            let (fx, fy) = self
                .leader_id
                .and_then(|lid| self.colonists.iter().find(|c| c.id == lid))
                .map_or((self.refuge_x, self.refuge_y), |l| (l.x, l.y));
            for i in 0..12 {
                let ang = (i as f32 / 12.0) * std::f32::consts::TAU;
                self.spawn_particle(
                    fx,
                    fy - 26.0,
                    ang.cos() * 28.0,
                    ang.sin() * 20.0 - 22.0,
                    crate::pixel_art::rgba(250, 212, 92, 255),
                    3,
                    0.95,
                );
            }
        }
        unlocked
    }
}
