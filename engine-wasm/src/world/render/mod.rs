// world/render/mod.rs — Orquestador del renderizador 2.5D en punto fijo 16.16 (Vista Centinela):
// limpia el framebuffer y coordina las pasadas de terreno, entidades ordenadas por Y y superposiciones.

mod entities_pass;
mod overlays;
mod primitives;
mod terrain_pass;

use super::types::TILE_SIZE;
use super::World;

use entities_pass::{build_and_sort_draw_list, render_sorted_entities};
use overlays::{render_drag_preview, render_particles_and_atmosphere};
use terrain_pass::render_terrain_and_zones;

/// Límites visibles de cámara y dimensiones del framebuffer para las pasadas de renderizado.
pub(super) struct RenderView {
    pub w: usize,
    pub h: usize,
    pub zoom: f32,
    pub view_l: f32,
    pub view_t: f32,
    pub view_r: f32,
    pub view_b: f32,
    pub min_tx: i32,
    pub max_tx: i32,
    pub min_ty: i32,
    pub max_ty: i32,
}

impl World {
    /// Renderiza el estado completo del mundo sobre `self.framebuffer` en formato RGBA8888.
    pub fn render_to_buffer(&mut self) {
        let w = self.fb_w;
        let h = self.fb_h;
        for px in self.framebuffer.as_chunks_mut::<4>().0 {
            px[0] = 18;
            px[1] = 44;
            px[2] = 54;
            px[3] = 255;
        }

        let zoom = self.zoom.clamp(0.65, 2.2);
        let half_w = (w as f32 * 0.5) / zoom;
        let half_h = (h as f32 * 0.5) / zoom;
        let view_l = self.cam_x - half_w;
        let view_t = self.cam_y - half_h;
        let view_r = self.cam_x + half_w;
        let view_b = self.cam_y + half_h;

        let view = RenderView {
            w,
            h,
            zoom,
            view_l,
            view_t,
            view_r,
            view_b,
            min_tx: ((view_l / TILE_SIZE as f32).floor() as i32 - 1).max(0),
            max_tx: ((view_r / TILE_SIZE as f32).ceil() as i32 + 1).min(self.grid_w as i32 - 1),
            min_ty: ((view_t / TILE_SIZE as f32).floor() as i32 - 1).max(0),
            max_ty: ((view_b / TILE_SIZE as f32).ceil() as i32 + 1).min(self.grid_h as i32 - 1),
        };

        render_terrain_and_zones(self, &view);
        build_and_sort_draw_list(self, &view);
        render_sorted_entities(self, &view);
        render_drag_preview(self, &view);
        render_particles_and_atmosphere(self, &view);
    }
}
