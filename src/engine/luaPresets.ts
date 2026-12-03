// luaPresets.ts — Plantillas ejecutables en Lua 5.5.1 para dirigir la colonia autónoma estilo RimWorld.
// Reutiliza `default_colony.lua` como fuente única para la plantilla balanceada, evitando código duplicado.

import defaultColonyLua from '../../engine-wasm/src/lua_vm/default_colony.lua?raw';

export interface LuaPreset {
  id: string;
  label: string;
  description: string;
  code: string;
}

export const LUA_PRESETS: LuaPreset[] = [
  {
    id: 'balanced',
    label: 'IA Dinámica Balanceada',
    description:
      'Reparte dinámicamente a los colonos entre tala, minado, arbustos, carpintería, puertas, suelos, cultivos y acarreo según sus estadísticas y déficit vivo.',
    code: defaultColonyLua,
  },
  {
    id: 'haul_first',
    label: 'Obra, Carpintería y Almacén',
    description:
      'Prioriza limpiar objetos del suelo, operar la Mesa del Carpintero y construir mesas, puertas, suelos de tablones y paredes.',
    code: `-- Lua 5.5.1 · Obra, carpintería, suelos de tablones, puertas y acarreo total
function on_world_init(seed)
  colony.log("Lua 5.5.1 · Obra, Carpintería y Almacén activada")
end

function on_tick(dt, tick)
  local stats = colony.get_stats()
  local list = colony.get_colonists()
  local okr, rid, rx, ry = colony.find_nearest(0, 0, "refuge")

  for i = 1, #list do
    local c = list[i]
    if not c.busy then
      local assigned = false

      if not assigned and c.energy < 0.20 then
        if okr then
          colony.command(c.id, "sleep", rid, rx + 20, ry + 16)
        else
          colony.command(c.id, "sleep", 0, c.home_x or c.x, c.home_y or c.y)
        end
        assigned = true
      end

      if not assigned and c.carrying_wood and stats.free_wall_blueprints > 0 then
        local okw, wid, wx, wy = colony.find_nearest(c.x, c.y, "wall_blueprint")
        if okw then
          colony.command(c.id, "build_wall", wid, wx, wy)
          assigned = true
        end
      end

      if not assigned and (c.carrying_door or (c.carrying_planks and c.carrying >= stats.door_plank_cost)) and stats.free_door_blueprints > 0 then
        local okd, did, dx, dy = colony.find_nearest(c.x, c.y, "door_blueprint")
        if okd then
          colony.command(c.id, "build_wall", did, dx, dy)
          assigned = true
        end
      end

      if not assigned and c.carrying_planks and c.carrying >= stats.plank_floor_cost and stats.free_floor_blueprints > 0 then
        local okfl, flid, flx, fly = colony.find_nearest(c.x, c.y, "floor_blueprint")
        if okfl then
          colony.command(c.id, "build_floor", flid, flx, fly)
          assigned = true
        end
      end

      if not assigned and c.carrying > 0 and stats.storage_cells > 0 then
        local ok, sid, sx, sy = colony.find_nearest(c.x, c.y, "storage_slot")
        if ok then
          colony.command(c.id, "haul_to_storage", sid, sx, sy)
          assigned = true
        end
      end

      if not assigned and stats.free_bench_blueprints > 0 and stats.wood >= stats.wood_bench_cost then
        local okb, bid, bx, by = colony.find_nearest(c.x, c.y, "bench_blueprint")
        if okb then
          colony.command(c.id, "build_bench", bid, bx, by)
          assigned = true
        end
      end

      if not assigned and stats.free_craft_benches > 0 and (c.has_cook or c.has_builder or (c.id + tick) % 3 == 0) then
        local okc, bid, bx, by = colony.find_nearest(c.x, c.y, "craft_bench")
        if okc then
          colony.command(c.id, "craft_carpenter", bid, bx, by)
          assigned = true
        end
      end

      if not assigned and stats.free_door_blueprints > 0 and (stats.crafted_doors >= 1 or stats.planks >= stats.door_plank_cost) then
        local okd, did, dx, dy = colony.find_nearest(c.x, c.y, "door_blueprint")
        if okd then
          colony.command(c.id, "build_wall", did, dx, dy)
          assigned = true
        end
      end

      if not assigned and stats.free_floor_blueprints > 0 and stats.planks >= stats.plank_floor_cost then
        local okfl, flid, flx, fly = colony.find_nearest(c.x, c.y, "floor_blueprint")
        if okfl then
          colony.command(c.id, "build_floor", flid, flx, fly)
          assigned = true
        end
      end

      if not assigned and stats.free_wall_blueprints > 0 and stats.wood >= stats.wood_wall_cost then
        local okw, wid, wx, wy = colony.find_nearest(c.x, c.y, "wall_blueprint")
        if okw then
          colony.command(c.id, "build_wall", wid, wx, wy)
          assigned = true
        end
      end

      if not assigned and stats.storage_cells > 0 and stats.free_loose_items > 0 and c.carrying == 0 then
        local ok, iid, ix, iy = colony.find_nearest(c.x, c.y, "loose_item")
        if ok then
          colony.command(c.id, "pickup_item", iid, ix, iy)
          assigned = true
        end
      end

      if not assigned and stats.designated_shrubs > 0 then
        local oks, sid, sx, sy = colony.find_nearest(c.x, c.y, "designated_shrub")
        if oks then
          colony.command(c.id, "cut_shrub", sid, sx, sy)
          assigned = true
        end
      end

      if not assigned and stats.designated_trees > 0 and (c.tool == "axe" or c.tool == "none") then
        local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_tree")
        if ok then
          colony.command(c.id, "gather_wood", pid, px, py)
          assigned = true
        end
      end

      if not assigned and stats.designated_ores > 0 and (c.tool == "pickaxe" or c.tool == "none") then
        local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_ore")
        if ok then
          colony.command(c.id, "gather_stone", pid, px, py)
          assigned = true
        end
      end

      if not assigned and stats.free_farm_tasks > 0 and (c.tool == "hoe" or c.tool == "shovel" or c.tool == "none") then
        local okf, fid, fx, fy = colony.find_nearest(c.x, c.y, "farm_task")
        if okf then
          colony.command(c.id, "tend_farm", fid, fx, fy)
          assigned = true
        end
      end

      if not assigned then
        local hx = c.home_x or rx
        local hy = c.home_y or ry
        local ang = tick * 0.24 + c.id * 1.9
        colony.command(c.id, "wander", 0, hx + math.cos(ang) * 90, hy + math.sin(ang) * 75)
      end
    end
  end
end`,
  },
  {
    id: 'forage_guard',
    label: 'Cultivo, Carpintería y Patrulla',
    description:
      'Prioriza siembra/cosecha irrigada con cubos, carpintería básica, corte de arbustos y patrulla cercana.',
    code: `-- Lua 5.5.1 · Cultivo, carpintería de apoyo y patrulla serena cercana al spawn
function on_world_init(seed)
  colony.log("Lua 5.5.1 · Cultivo y Patrulla activa")
end

function on_tick(dt, tick)
  local stats = colony.get_stats()
  local list = colony.get_colonists()
  local okr, rid, rx, ry = colony.find_nearest(0, 0, "refuge")

  for i = 1, #list do
    local c = list[i]
    if not c.busy then
      local assigned = false

      if not assigned and c.energy < 0.22 then
        if okr then
          colony.command(c.id, "sleep", rid, rx + 20, ry + 14)
        else
          colony.command(c.id, "sleep", 0, c.home_x or c.x, c.home_y or c.y)
        end
        assigned = true
      end

      if not assigned and c.carrying > 0 and stats.storage_cells > 0 then
        local ok, sid, sx, sy = colony.find_nearest(c.x, c.y, "storage_slot")
        if ok then
          colony.command(c.id, "haul_to_storage", sid, sx, sy)
          assigned = true
        end
      end

      if not assigned and stats.free_farm_tasks > 0 and (c.has_farmer or (c.id + tick) % 2 == 0) and (c.tool == "hoe" or c.tool == "shovel" or c.tool == "none") then
        local okf, fid, fx, fy = colony.find_nearest(c.x, c.y, "farm_task")
        if okf then
          colony.command(c.id, "tend_farm", fid, fx, fy)
          assigned = true
        end
      end

      if not assigned and stats.free_craft_benches > 0 and (c.has_cook or c.has_builder) then
        local okc, bid, bx, by = colony.find_nearest(c.x, c.y, "craft_bench")
        if okc then
          colony.command(c.id, "craft_carpenter", bid, bx, by)
          assigned = true
        end
      end

      if not assigned and stats.designated_shrubs > 0 then
        local oks, sid, sx, sy = colony.find_nearest(c.x, c.y, "designated_shrub")
        if oks then
          colony.command(c.id, "cut_shrub", sid, sx, sy)
          assigned = true
        end
      end

      if not assigned and stats.designated_ores > 0 and c.has_miner and (c.tool == "pickaxe" or c.tool == "none") then
        local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_ore")
        if ok then
          colony.command(c.id, "gather_stone", pid, px, py)
          assigned = true
        end
      end

      if not assigned and stats.designated_trees > 0 and c.has_lumberjack and (c.tool == "axe" or c.tool == "none") then
        local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_tree")
        if ok then
          colony.command(c.id, "gather_wood", pid, px, py)
          assigned = true
        end
      end

      if not assigned and c.has_farmer and stats.storage_cells > 0 then
        local ok, pid, px, py = colony.find_nearest(c.x, c.y, "berry")
        if ok then
          colony.command(c.id, "gather_food", pid, px, py)
          assigned = true
        end
      end

      if not assigned then
        local hx = c.home_x or rx
        local hy = c.home_y or ry
        local ang = tick * 0.35 + c.id * 1.5
        colony.command(c.id, "wander", 0, hx + math.cos(ang) * 105, hy + math.sin(ang) * 85)
      end
    end
  end
end`,
  },
];
