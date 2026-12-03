// world/zones/mod.rs — Coordinador modular de zonas, construcciones, parcelas y herramientas de arrastre:
// expone utilidades base compartidas por almacenamiento, edificación, agricultura y brochas RimWorld.

mod buildings;
mod drag_brush;
mod farming_and_flora;
mod storage_and_orders;

use super::types::{ProfessionKind, PropKind, StructureState, TileBiome, TILE_SIZE};
use super::World;

impl World {
    /// Devuelve verdadero si existe actualmente un árbol maduro vivo sobre la loseta `(gx, gy)`.
    pub fn has_tree_on_tile(&self, gx: usize, gy: usize) -> bool {
        self.props.iter().any(|p| {
            p.kind == PropKind::Tree
                && p.amount > 0
                && (p.x / TILE_SIZE as f32).floor() as usize == gx
                && (p.y / TILE_SIZE as f32).floor() as usize == gy
        })
    }

    /// Indica si la loseta `(gx, gy)` corresponde a la hoguera central del refugio.
    pub(super) fn is_refuge_tile(&self, gx: usize, gy: usize) -> bool {
        let rx_tile = (self.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry_tile = (self.refuge_y / TILE_SIZE as f32).floor() as usize;
        gx == rx_tile && gy == ry_tile
    }

    /// Indica si la loseta tiene una estructura sólida o una parcela forestal activa.
    pub(super) fn has_blocking_structure_or_sapling(&self, idx: usize) -> bool {
        self.structures
            .get(idx)
            .map_or(false, |s| s.state != StructureState::None)
            || self
                .sapling_plots
                .get(idx)
                .map_or(false, |sp| sp.active)
    }

    /// Devuelve el nombre del bioma regional bajo la cámara actual.
    pub fn camera_biome_label(&self) -> &'static str {
        let gx = ((self.cam_x / TILE_SIZE as f32).floor() as isize)
            .clamp(0, self.grid_w as isize - 1) as usize;
        let gy = ((self.cam_y / TILE_SIZE as f32).floor() as isize)
            .clamp(0, self.grid_h as isize - 1) as usize;
        let cell = self.tiles[gy * self.grid_w + gx];
        if cell.biome == TileBiome::DeepSea {
            self.biome.label_es()
        } else {
            cell.biome.label_es()
        }
    }

    /// Activa o desactiva una profesión en un colono según su código numérico.
    pub fn toggle_colonist_profession(&mut self, colonist_id: u32, prof_code: u8) -> bool {
        let Some(kind) = ProfessionKind::from_u8(prof_code) else {
            return false;
        };
        if let Some(col) = self.colonists.iter_mut().find(|c| c.id == colonist_id) {
            col.toggle_profession(kind)
        } else {
            false
        }
    }
}
