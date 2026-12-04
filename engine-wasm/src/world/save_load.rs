// world/save_load.rs — Serialización y deserialización determinista sin dependencias externas
// para guardar y cargar colonias completas desde OPFS (Origin Private File System) en el navegador.

use std::collections::VecDeque;

use crate::pixel_art::{ColonistAnim, ColonistAppearance, PixelAtlas, ToolKind};

use super::focus::{FocusTreeState, LeaderCriterion};
use super::types::{
    BenchKind, BenchState, BiomeArchetype, CarpenterBench, Colonist, ColonistIntent,
    ColonistStats, CropKind, CropStage, DragPreviewState, FarmCell, FloorCell, FloorItem,
    FloorItemKind, FloorState, Particle, ProfessionEntry, ProfessionKind, PropKind, SaplingCell,
    StructureCell, StructureState, TileBiome, TileCell, TileKind, WallCell, WallState, WorldProp,
};
use super::World;

const SAVE_MAGIC: &str = "SILT_RAIZ_SAVE_V1";

/// Codifica bytes UTF-8 a hexadecimal en minúsculas para evitar conflictos con delimitadores.
fn hex_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.as_bytes() {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

/// Decodifica una cadena hexadecimal generada por `hex_encode` a `String` UTF-8.
fn hex_decode(hex: &str) -> Option<String> {
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    let raw = hex.as_bytes();
    for pair in raw.chunks_exact(2) {
        let hi = (pair[0] as char).to_digit(16)? as u8;
        let lo = (pair[1] as char).to_digit(16)? as u8;
        bytes.push((hi << 4) | lo);
    }
    String::from_utf8(bytes).ok()
}

fn tile_kind_from_u8(v: u8) -> TileKind {
    match v {
        0 => TileKind::Sea,
        2 => TileKind::Stone,
        3 => TileKind::River,
        _ => TileKind::Earth,
    }
}

fn tile_biome_from_u8(v: u8) -> TileBiome {
    match v {
        1 => TileBiome::PineTaiga,
        2 => TileBiome::WillowSwamp,
        3 => TileBiome::PalmCoast,
        4 => TileBiome::RockyHighland,
        5 => TileBiome::DeepSea,
        6 => TileBiome::FreshwaterRiver,
        _ => TileBiome::OakForest,
    }
}

fn wall_state_from_u8(v: u8) -> WallState {
    match v {
        1 => WallState::WoodBlueprint,
        2 => WallState::WoodWall,
        3 => WallState::DoorBlueprint,
        4 => WallState::WoodDoor,
        _ => WallState::None,
    }
}

fn floor_state_from_u8(v: u8) -> FloorState {
    match v {
        1 => FloorState::WoodPlankBlueprint,
        2 => FloorState::WoodPlank,
        _ => FloorState::None,
    }
}

fn crop_stage_from_u8(v: u8) -> CropStage {
    match v {
        1 => CropStage::Planted,
        2 => CropStage::Growing,
        3 => CropStage::Mature,
        _ => CropStage::Untilled,
    }
}

fn structure_state_from_u8(v: u8) -> StructureState {
    match v {
        1 => StructureState::FurnaceBlueprint,
        2 => StructureState::Furnace,
        3 => StructureState::StatueBlueprint,
        4 => StructureState::Statue,
        _ => StructureState::None,
    }
}

fn prop_kind_from_u8(v: u8) -> PropKind {
    match v {
        0 => PropKind::Tree,
        1 => PropKind::Shrub,
        3 => PropKind::Refuge,
        4 => PropKind::OreVein,
        _ => PropKind::Resource,
    }
}

fn tool_kind_from_u8(v: u8) -> ToolKind {
    match v {
        1 => ToolKind::Shovel,
        2 => ToolKind::Pickaxe,
        3 => ToolKind::Sword,
        4 => ToolKind::Axe,
        5 => ToolKind::Hoe,
        6 => ToolKind::Chisel,
        _ => ToolKind::None,
    }
}

fn anim_from_u8(v: u8) -> ColonistAnim {
    match v {
        1 => ColonistAnim::Walk,
        2 => ColonistAnim::Work,
        3 => ColonistAnim::Carry,
        4 => ColonistAnim::Swim,
        5 => ColonistAnim::Sleep,
        _ => ColonistAnim::Idle,
    }
}

fn opt_u32_to_i64(v: Option<u32>) -> i64 {
    v.map_or(-1, |x| x as i64)
}

fn opt_usize_to_i64(v: Option<usize>) -> i64 {
    v.map_or(-1, |x| x as i64)
}

fn parse_opt_u32(s: &str) -> Option<u32> {
    let v: i64 = s.parse().ok()?;
    if v >= 0 {
        Some(v as u32)
    } else {
        None
    }
}

fn parse_opt_usize(s: &str, max_len: usize) -> Option<usize> {
    let v: i64 = s.parse().ok()?;
    if v >= 0 && (v as usize) < max_len {
        Some(v as usize)
    } else {
        None
    }
}

impl World {
    /// Serializa el estado completo de la colonia y su script Lua en un formato compacto para OPFS.
    pub fn export_save_data(&self, lua_source: &str) -> String {
        use std::fmt::Write;

        let mut out = String::with_capacity(self.tiles.len() * 24 + 8192);
        let _ = writeln!(out, "{SAVE_MAGIC}");
        let _ = writeln!(
            out,
            "M|{}|{}|{}|{}|{}|{}|{}|{}|{:.5}|{:.5}|{:.5}|{:.4}|{:.4}|{:.4}|{:.2}|{:.2}|{:.2}|{:.2}|{:.4}|{}|{}|{}|{}|{}|{}|{}|{:.3}|{}|{}|{}",
            self.seed,
            self.biome_guide,
            self.map_size_code,
            hex_encode(&self.colony_name),
            self.biome as u8,
            self.grid_w,
            self.grid_h,
            self.cycle,
            self.time_of_day,
            self.sim_time,
            self.tick_count,
            self.sea_level,
            self.forest_density,
            self.stone_density,
            self.refuge_x,
            self.refuge_y,
            self.cam_x,
            self.cam_y,
            self.zoom,
            self.bench_placement_rotation % 4,
            self.next_bench_id,
            self.next_item_id,
            self.leader_criterion as u8,
            opt_u32_to_i64(self.leader_id),
            self.focus_tree.unlocked_mask,
            self.focus_tree.active_node.map_or(-1i32, |n| n as i32),
            self.focus_tree.progress,
            self.focus_tree.total_xp,
            u8::from(self.focus_tree.auto_enabled),
            self.focus_tree.orders_relayed,
        );

        for t in &self.tiles {
            let _ = writeln!(
                out,
                "T|{}|{}|{}|{:.4}|{:.4}",
                t.kind as u8, t.biome as u8, t.variant, t.elevation, t.moisture
            );
        }

        for (idx, active) in self.storage_zones.iter().enumerate() {
            if *active {
                let _ = writeln!(out, "Z|{idx}");
            }
        }

        for (idx, wc) in self.walls.iter().enumerate() {
            if wc.state != WallState::None {
                let _ = writeln!(
                    out,
                    "W|{}|{}|{:.4}|{}|{}|{}|{}|{}",
                    idx,
                    wc.state as u8,
                    wc.progress,
                    wc.durability,
                    wc.max_durability,
                    wc.delivered_materials,
                    u8::from(wc.delivered_door),
                    opt_u32_to_i64(wc.reserved_by)
                );
            }
        }

        for (idx, fc) in self.floors.iter().enumerate() {
            if fc.state != FloorState::None {
                let _ = writeln!(
                    out,
                    "F|{}|{}|{:.4}|{}|{}|{}|{}",
                    idx,
                    fc.state as u8,
                    fc.progress,
                    fc.durability,
                    fc.max_durability,
                    fc.delivered_materials,
                    opt_u32_to_i64(fc.reserved_by)
                );
            }
        }

        for (idx, fp) in self.farm_plots.iter().enumerate() {
            if fp.active {
                let _ = writeln!(
                    out,
                    "A|{}|{}|{}|{:.4}|{}",
                    idx,
                    fp.crop as u8,
                    fp.stage as u8,
                    fp.growth,
                    opt_u32_to_i64(fp.reserved_by)
                );
            }
        }

        for (idx, sc) in self.structures.iter().enumerate() {
            if sc.state != StructureState::None {
                let _ = writeln!(
                    out,
                    "U|{}|{}|{:.4}|{}|{}|{}|{}",
                    idx,
                    sc.state as u8,
                    sc.progress,
                    sc.durability,
                    sc.max_durability,
                    sc.delivered_materials,
                    opt_u32_to_i64(sc.reserved_by)
                );
            }
        }

        for (idx, sp) in self.sapling_plots.iter().enumerate() {
            if sp.active {
                let _ = writeln!(
                    out,
                    "S|{}|{}|{}|{}|{:.4}|{}",
                    idx,
                    sp.species,
                    u8::from(sp.planted),
                    sp.stage,
                    sp.growth,
                    opt_u32_to_i64(sp.reserved_by)
                );
            }
        }

        for b in &self.benches {
            let _ = writeln!(
                out,
                "B|{}|{}|{}|{}|{}|{:.2}|{:.2}|{}|{:.4}|{:.4}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                b.id,
                b.kind as u8,
                b.rotation % 4,
                b.gx,
                b.gy,
                b.x,
                b.y,
                b.state as u8,
                b.build_progress,
                b.craft_progress,
                b.active_recipe as u8,
                u8::from(b.auto_craft),
                b.queued_orders,
                b.durability,
                b.max_durability,
                b.build_delivered,
                b.craft_input_stock,
                b.craft_input_kind.map_or(-1i32, |k| k as i32),
                opt_u32_to_i64(b.reserved_by)
            );
        }

        for p in &self.props {
            let _ = writeln!(
                out,
                "P|{}|{}|{}|{:.2}|{:.2}|{}|{:.4}|{}",
                p.id,
                p.kind as u8,
                p.subtype,
                p.x,
                p.y,
                p.amount,
                p.sway_phase,
                u8::from(p.designated)
            );
        }

        for it in &self.floor_items {
            let _ = writeln!(
                out,
                "I|{}|{}|{:.2}|{:.2}|{}|{}|{}|{}|{}",
                it.id,
                it.kind as u8,
                it.x,
                it.y,
                it.amount,
                it.durability,
                it.max_durability,
                u8::from(it.in_storage),
                opt_u32_to_i64(it.reserved_by)
            );
        }

        for col in &self.colonists {
            let prof_str = col
                .professions
                .iter()
                .map(|p| format!("{}:{}:{}", p.kind as u8, p.level, p.xp))
                .collect::<Vec<_>>()
                .join(",");
            let _ = writeln!(
                out,
                "C|{}|{}|{}|{}|{}|{}|{}|{}|{}|{:.4}|{:.2}|{:.2}|{:.2}|{:.2}|{:.2}|{:.2}|{}|{}|{:.4}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{:.4}|{:.2}|{:.2}|{:.4}|{:.4}|{:.4}|{:.4}|{:.2}|{:.2}|{:.4}|{}|{}|{}|{:.4}|{:.4}|{}",
                col.id,
                hex_encode(&col.name),
                hex_encode(&col.role),
                col.appearance.seed,
                col.stats.strength,
                col.stats.speed,
                col.stats.dexterity,
                col.stats.endurance,
                col.stats.charisma,
                col.morale_bonus,
                col.x,
                col.y,
                col.home_x,
                col.home_y,
                col.vx,
                col.vy,
                col.facing,
                col.anim as u8,
                col.anim_time,
                col.intent as u8,
                opt_u32_to_i64(col.target_prop_id),
                opt_u32_to_i64(col.target_item_id),
                opt_usize_to_i64(col.target_wall_tile),
                opt_usize_to_i64(col.target_floor_tile),
                opt_u32_to_i64(col.target_bench_id),
                opt_usize_to_i64(col.target_farm_tile),
                opt_usize_to_i64(col.target_structure_tile),
                opt_usize_to_i64(col.target_sapling_tile),
                opt_u32_to_i64(col.target_colonist_id),
                u8::from(col.order_confirmed),
                col.order_wait_timer,
                col.target_x,
                col.target_y,
                col.work_progress,
                col.stuck_timer,
                col.last_dist_to_target,
                col.idle_timer,
                col.cached_wp_x,
                col.cached_wp_y,
                col.wp_refresh_timer,
                col.equipped_tool as u8,
                col.carrying_item.map_or(-1i32, |k| k as i32),
                col.carry_amount,
                col.energy,
                col.hydration,
                prof_str
            );
        }

        if !lua_source.trim().is_empty() {
            let _ = writeln!(out, "L|{}", hex_encode(lua_source));
        }
        out
    }

    /// Reconstruye una instancia completa de `World` y su script Lua desde una cadena guardada en OPFS.
    pub fn import_save_data(raw: &str, fb_w: usize, fb_h: usize) -> Option<(Self, Option<String>)> {
        let mut lines = raw.lines().filter(|l| !l.trim().is_empty());
        let magic = lines.next()?.trim();
        if magic != SAVE_MAGIC {
            return None;
        }

        let meta_parts: Vec<&str> = lines.next()?.split('|').collect();
        if meta_parts.first().copied() != Some("M") || meta_parts.len() < 31 {
            return None;
        }

        let seed: u64 = meta_parts[1].parse().ok()?;
        let biome_guide: u8 = meta_parts[2].parse().ok()?;
        let map_size_code: u8 = meta_parts[3].parse().ok()?;
        let colony_name = hex_decode(meta_parts[4])?;
        let biome_u8: u8 = meta_parts[5].parse().ok()?;
        let biome = BiomeArchetype::from_seed_and_guide(seed, (biome_u8 % 6) + 1);
        let grid_w: usize = meta_parts[6].parse().ok()?;
        let grid_h: usize = meta_parts[7].parse().ok()?;
        if !(16..=128).contains(&grid_w) || !(16..=128).contains(&grid_h) {
            return None;
        }
        let total = grid_w * grid_h;

        let cycle: i32 = meta_parts[8].parse().ok()?;
        let time_of_day: f32 = meta_parts[9].parse::<f32>().ok()?.clamp(0.0, 1.0);
        let sim_time: f32 = meta_parts[10].parse().ok()?;
        let tick_count: u64 = meta_parts[11].parse().ok()?;
        let sea_level: f32 = meta_parts[12].parse().ok()?;
        let forest_density: f32 = meta_parts[13].parse().ok()?;
        let stone_density: f32 = meta_parts[14].parse().ok()?;
        let refuge_x: f32 = meta_parts[15].parse().ok()?;
        let refuge_y: f32 = meta_parts[16].parse().ok()?;
        let cam_x: f32 = meta_parts[17].parse().ok()?;
        let cam_y: f32 = meta_parts[18].parse().ok()?;
        let zoom: f32 = meta_parts[19].parse::<f32>().ok()?.clamp(0.65, 2.2);
        let bench_placement_rotation: u8 = meta_parts[20].parse::<u8>().ok()? % 4;
        let next_bench_id: u32 = meta_parts[21].parse().ok()?;
        let next_item_id: u32 = meta_parts[22].parse().ok()?;
        let leader_criterion = LeaderCriterion::from_u8(meta_parts[23].parse().ok()?);
        let leader_id = parse_opt_u32(meta_parts[24]);
        let unlocked_mask: u8 = meta_parts[25].parse().ok()?;
        let active_node_raw: i32 = meta_parts[26].parse().ok()?;
        let active_node = if active_node_raw >= 0 {
            Some(active_node_raw as u8)
        } else {
            None
        };
        let focus_progress: f32 = meta_parts[27].parse().ok()?;
        let total_xp: u32 = meta_parts[28].parse().ok()?;
        let auto_enabled = meta_parts[29] == "1";
        let orders_relayed: u32 = meta_parts[30].parse().ok()?;

        let mut tiles = Vec::with_capacity(total);
        let mut storage_zones = vec![false; total];
        let mut walls = vec![WallCell::default(); total];
        let mut floors = vec![FloorCell::default(); total];
        let mut farm_plots = vec![FarmCell::default(); total];
        let mut structures = vec![StructureCell::default(); total];
        let mut sapling_plots = vec![SaplingCell::default(); total];
        let mut benches = Vec::new();
        let mut props = Vec::new();
        let mut floor_items = Vec::new();
        let mut colonists = Vec::new();
        let mut lua_source: Option<String> = None;

        for line in lines {
            let p: Vec<&str> = line.split('|').collect();
            match p.first().copied() {
                Some("T") if p.len() >= 6 => {
                    tiles.push(TileCell {
                        kind: tile_kind_from_u8(p[1].parse().ok()?),
                        biome: tile_biome_from_u8(p[2].parse().ok()?),
                        variant: p[3].parse().ok()?,
                        elevation: p[4].parse().ok()?,
                        moisture: p[5].parse().ok()?,
                    });
                }
                Some("Z") if p.len() >= 2 => {
                    if let Ok(idx) = p[1].parse::<usize>()
                        && idx < total
                    {
                        storage_zones[idx] = true;
                    }
                }
                Some("W") if p.len() >= 9 => {
                    if let Ok(idx) = p[1].parse::<usize>()
                        && idx < total
                    {
                        walls[idx] = WallCell {
                            state: wall_state_from_u8(p[2].parse().ok()?),
                            progress: p[3].parse().ok()?,
                            durability: p[4].parse().ok()?,
                            max_durability: p[5].parse().ok()?,
                            delivered_materials: p[6].parse().ok()?,
                            delivered_door: p[7] == "1",
                            reserved_by: parse_opt_u32(p[8]),
                        };
                    }
                }
                Some("F") if p.len() >= 8 => {
                    if let Ok(idx) = p[1].parse::<usize>()
                        && idx < total
                    {
                        floors[idx] = FloorCell {
                            state: floor_state_from_u8(p[2].parse().ok()?),
                            progress: p[3].parse().ok()?,
                            durability: p[4].parse().ok()?,
                            max_durability: p[5].parse().ok()?,
                            delivered_materials: p[6].parse().ok()?,
                            reserved_by: parse_opt_u32(p[7]),
                        };
                    }
                }
                Some("A") if p.len() >= 6 => {
                    if let Ok(idx) = p[1].parse::<usize>()
                        && idx < total
                    {
                        farm_plots[idx] = FarmCell {
                            active: true,
                            crop: CropKind::from_u8(p[2].parse().ok()?),
                            stage: crop_stage_from_u8(p[3].parse().ok()?),
                            growth: p[4].parse().ok()?,
                            reserved_by: parse_opt_u32(p[5]),
                        };
                    }
                }
                Some("U") if p.len() >= 8 => {
                    if let Ok(idx) = p[1].parse::<usize>()
                        && idx < total
                    {
                        structures[idx] = StructureCell {
                            state: structure_state_from_u8(p[2].parse().ok()?),
                            progress: p[3].parse().ok()?,
                            durability: p[4].parse().ok()?,
                            max_durability: p[5].parse().ok()?,
                            delivered_materials: p[6].parse().ok()?,
                            reserved_by: parse_opt_u32(p[7]),
                        };
                    }
                }
                Some("S") if p.len() >= 7 => {
                    if let Ok(idx) = p[1].parse::<usize>()
                        && idx < total
                    {
                        sapling_plots[idx] = SaplingCell {
                            active: true,
                            species: p[2].parse().ok()?,
                            planted: p[3] == "1",
                            stage: p[4].parse().ok()?,
                            growth: p[5].parse().ok()?,
                            reserved_by: parse_opt_u32(p[6]),
                        };
                    }
                }
                Some("B") if p.len() >= 20 => {
                    let craft_kind_i: i32 = p[18].parse().ok()?;
                    let craft_input_kind = if craft_kind_i >= 0 {
                        Some(FloorItemKind::from_u8(craft_kind_i as u8))
                    } else {
                        None
                    };
                    benches.push(CarpenterBench {
                        id: p[1].parse().ok()?,
                        kind: if p[2] == "1" {
                            BenchKind::Mason
                        } else {
                            BenchKind::Carpenter
                        },
                        rotation: p[3].parse::<u8>().ok()? % 4,
                        gx: p[4].parse().ok()?,
                        gy: p[5].parse().ok()?,
                        x: p[6].parse().ok()?,
                        y: p[7].parse().ok()?,
                        state: if p[8] == "1" {
                            BenchState::Built
                        } else {
                            BenchState::Blueprint
                        },
                        build_progress: p[9].parse().ok()?,
                        craft_progress: p[10].parse().ok()?,
                        active_recipe: super::types::CraftRecipe::from_u8(p[11].parse().ok()?),
                        auto_craft: p[12] == "1",
                        queued_orders: p[13].parse().ok()?,
                        durability: p[14].parse().ok()?,
                        max_durability: p[15].parse().ok()?,
                        build_delivered: p[16].parse().ok()?,
                        craft_input_stock: p[17].parse().ok()?,
                        craft_input_kind,
                        reserved_by: parse_opt_u32(p[19]),
                    });
                }
                Some("P") if p.len() >= 9 => {
                    props.push(WorldProp {
                        id: p[1].parse().ok()?,
                        kind: prop_kind_from_u8(p[2].parse().ok()?),
                        subtype: p[3].parse().ok()?,
                        x: p[4].parse().ok()?,
                        y: p[5].parse().ok()?,
                        amount: p[6].parse().ok()?,
                        sway_phase: p[7].parse().ok()?,
                        designated: p[8] == "1",
                    });
                }
                Some("I") if p.len() >= 10 => {
                    floor_items.push(FloorItem {
                        id: p[1].parse().ok()?,
                        kind: FloorItemKind::from_u8(p[2].parse().ok()?),
                        x: p[3].parse().ok()?,
                        y: p[4].parse().ok()?,
                        amount: p[5].parse().ok()?,
                        durability: p[6].parse().ok()?,
                        max_durability: p[7].parse().ok()?,
                        in_storage: p[8] == "1",
                        reserved_by: parse_opt_u32(p[9]),
                    });
                }
                Some("C") if p.len() >= 47 => {
                    let carry_kind_i: i32 = p[42].parse().ok()?;
                    let carrying_item = if carry_kind_i >= 0 {
                        Some(FloorItemKind::from_u8(carry_kind_i as u8))
                    } else {
                        None
                    };
                    let mut professions = Vec::new();
                    for tok in p[46].split(',').filter(|t| !t.is_empty()) {
                        let parts: Vec<&str> = tok.split(':').collect();
                        if parts.len() == 3
                            && let (Ok(kc), Ok(lvl), Ok(xp)) = (
                                parts[0].parse::<u8>(),
                                parts[1].parse::<u8>(),
                                parts[2].parse::<u32>(),
                            )
                            && let Some(kind) = ProfessionKind::from_u8(kc)
                        {
                            professions.push(ProfessionEntry { kind, level: lvl, xp });
                        }
                    }
                    if professions.is_empty() {
                        professions.push(ProfessionEntry {
                            kind: ProfessionKind::Hauler,
                            level: 1,
                            xp: 0,
                        });
                    }
                    let mut col = Colonist {
                        id: p[1].parse().ok()?,
                        name: hex_decode(p[2])?,
                        role: hex_decode(p[3])?,
                        professions,
                        stats: ColonistStats {
                            strength: p[5].parse().ok()?,
                            speed: p[6].parse().ok()?,
                            dexterity: p[7].parse().ok()?,
                            endurance: p[8].parse().ok()?,
                            charisma: p[9].parse().ok()?,
                        },
                        morale_bonus: p[10].parse().ok()?,
                        appearance: ColonistAppearance::from_seed(p[4].parse().ok()?),
                        x: p[11].parse().ok()?,
                        y: p[12].parse().ok()?,
                        home_x: p[13].parse().ok()?,
                        home_y: p[14].parse().ok()?,
                        vx: p[15].parse().ok()?,
                        vy: p[16].parse().ok()?,
                        facing: p[17].parse().ok()?,
                        anim: anim_from_u8(p[18].parse().ok()?),
                        anim_time: p[19].parse().ok()?,
                        intent: ColonistIntent::from_u8(p[20].parse().ok()?),
                        target_prop_id: parse_opt_u32(p[21]),
                        target_item_id: parse_opt_u32(p[22]),
                        target_wall_tile: parse_opt_usize(p[23], total),
                        target_floor_tile: parse_opt_usize(p[24], total),
                        target_bench_id: parse_opt_u32(p[25]),
                        target_farm_tile: parse_opt_usize(p[26], total),
                        target_structure_tile: parse_opt_usize(p[27], total),
                        target_sapling_tile: parse_opt_usize(p[28], total),
                        target_colonist_id: parse_opt_u32(p[29]),
                        order_confirmed: p[30] == "1",
                        order_wait_timer: p[31].parse().ok()?,
                        target_x: p[32].parse().ok()?,
                        target_y: p[33].parse().ok()?,
                        work_progress: p[34].parse().ok()?,
                        stuck_timer: p[35].parse().ok()?,
                        last_dist_to_target: p[36].parse().ok()?,
                        idle_timer: p[37].parse().ok()?,
                        cached_wp_x: p[38].parse().ok()?,
                        cached_wp_y: p[39].parse().ok()?,
                        wp_refresh_timer: p[40].parse().ok()?,
                        equipped_tool: tool_kind_from_u8(p[41].parse().ok()?),
                        carrying_item,
                        carry_amount: p[43].parse().ok()?,
                        energy: p[44].parse::<f32>().ok()?.clamp(0.0, 1.0),
                        hydration: p[45].parse::<f32>().ok()?.clamp(0.0, 1.0),
                        frames: Vec::new(),
                    };
                    col.rebuild_sprite_cache();
                    colonists.push(col);
                }
                Some("L") if p.len() >= 2 => {
                    lua_source = hex_decode(p[1]);
                }
                _ => {}
            }
        }

        if tiles.len() != total || colonists.is_empty() {
            return None;
        }

        let fw = fb_w.max(64);
        let fh = fb_h.max(64);
        let mut world = Self {
            seed,
            biome_guide,
            colony_name,
            biome,
            map_size_code,
            grid_w,
            grid_h,
            tiles,
            storage_zones,
            walls,
            floors,
            farm_plots,
            structures,
            sapling_plots,
            benches,
            next_bench_id,
            props,
            floor_items,
            next_item_id,
            colonists,
            atlas: PixelAtlas::generate(seed),
            particles: vec![Particle::default(); 180],
            particle_cursor: 0,
            refuge_x,
            refuge_y,
            wood: 0,
            wood_oak: 0,
            wood_pine: 0,
            wood_willow: 0,
            wood_palm: 0,
            sticks: 0,
            stone: 0,
            coal: 0,
            food: 0,
            potatoes: 0,
            carrots: 0,
            potato_seeds: 0,
            carrot_seeds: 0,
            tree_saplings: 0,
            planks: 0,
            stone_bricks: 0,
            cups: 0,
            buckets: 0,
            crafted_doors: 0,
            barrels: 0,
            crafted_furnaces: 0,
            crafted_statues: 0,
            loose_items_count: 0,
            stored_items_count: 0,
            storage_cells_count: 0,
            designated_trees_count: 0,
            designated_ores_count: 0,
            designated_shrubs_count: 0,
            wall_blueprints_count: 0,
            built_walls_count: 0,
            door_blueprints_count: 0,
            built_doors_count: 0,
            floor_blueprints_count: 0,
            built_floors_count: 0,
            bench_blueprints_count: 0,
            built_benches_count: 0,
            mason_bench_blueprints_count: 0,
            built_mason_benches_count: 0,
            furnace_blueprints_count: 0,
            built_furnaces_count: 0,
            statue_blueprints_count: 0,
            built_statues_count: 0,
            craft_tasks_count: 0,
            farm_cells_count: 0,
            farm_tasks_count: 0,
            sapling_tasks_count: 0,
            planted_saplings_count: 0,
            cycle,
            time_of_day,
            sim_time,
            tick_count,
            sea_level,
            forest_density,
            stone_density,
            cam_x,
            cam_y,
            zoom,
            selected_colonist_id: None,
            selected_prop_id: None,
            selected_item_id: None,
            selected_farm_tile: None,
            selected_bench_id: None,
            selected_wall_tile: None,
            selected_floor_tile: None,
            selected_structure_tile: None,
            drag_preview: DragPreviewState::default(),
            bench_placement_rotation,
            leader_criterion,
            leader_id,
            focus_tree: FocusTreeState {
                unlocked_mask,
                active_node,
                progress: focus_progress,
                total_xp,
                auto_enabled,
                orders_relayed,
            },
            framebuffer: vec![0; fw * fh * 4],
            fb_w: fw,
            fb_h: fh,
            bfs_parent: vec![-1; total],
            bfs_queue: VecDeque::with_capacity(512),
            waypoints_scratch: Vec::with_capacity(16),
            draw_list_scratch: Vec::with_capacity(256),
        };

        world.recount_storage_totals();
        if world.leader_id.is_none() {
            world.elect_leader();
        }
        Some((world, lua_source))
    }
}
