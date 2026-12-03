// luaPresets.ts — Plantillas ejecutables en Lua 5.5.1 para dirigir la colonia autónoma estilo RimWorld.

export interface LuaPreset {
  id: string;
  label: string;
  description: string;
  code: string;
}

export const LUA_PRESETS: LuaPreset[] = [
  {
    id: 'balanced',
    label: 'Colonia Tranquila y Órdenes',
    description:
      'Pasean tranquilos cerca de su aparición y atienden almacén, paredes de troncos, cultivos, tala, minado y corte de arbustos.',
    code: `-- IA Autónoma de Colonia en Lua 5.5.1 (Sin control manual de colonos)
-- Los colonos pasean tranquilos cerca de donde aparecieron hasta que el jugador
-- designa almacén, paredes de troncos, cultivos, tala de árboles, minado o corte de arbustos.
-- Regla de herramientas: nunca picar piedra con hacha ni talar árbol con pico.

function on_world_init(seed)
  local stats = colony.get_stats()
  colony.log("Colonia Lua 5.5.1 · " .. tostring(stats.biome) .. " · Semilla " .. tostring(seed))
end

function on_tick(dt, tick)
  local stats = colony.get_stats()
  local list = colony.get_colonists()
  local okr, rid, rx, ry = colony.find_nearest(0, 0, "refuge")

  for i = 1, #list do
    local c = list[i]
    if not c.busy then
      local assigned = false

      if not assigned and c.carrying_wood and stats.free_wall_blueprints > 0 and (c.has_builder or stats.storage_cells == 0 or (c.id + tick) % 2 == 0) then
        local okw, wid, wx, wy = colony.find_nearest(c.x, c.y, "wall_blueprint")
        if okw then
          colony.command(c.id, "build_wall", wid, wx, wy)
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

      if not assigned and c.energy < 0.22 then
        if okr then
          colony.command(c.id, "sleep", rid, rx + 22, ry + 16)
        else
          colony.command(c.id, "sleep", 0, c.home_x, c.home_y)
        end
        assigned = true
      end

      if not assigned and stats.free_wall_blueprints > 0 and stats.wood >= stats.wood_wall_cost and (c.has_builder or (c.id + tick) % 2 == 0) then
        local okw, wid, wx, wy = colony.find_nearest(c.x, c.y, "wall_blueprint")
        if okw then
          colony.command(c.id, "build_wall", wid, wx, wy)
          assigned = true
        end
      end

      if not assigned and stats.designated_trees > 0 and (c.has_lumberjack or (c.id + tick) % 3 == 0) then
        if c.tool == "axe" then
          local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_tree")
          if ok then
            colony.command(c.id, "gather_wood", pid, px, py)
            assigned = true
          end
        elseif c.carrying == 0 then
          local okt, tid, tx, ty = colony.find_nearest(c.x, c.y, "axe")
          if okt then
            colony.command(c.id, "equip_tool", tid, tx, ty)
            assigned = true
          elseif c.tool == "none" then
            local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_tree")
            if ok then
              colony.command(c.id, "gather_wood", pid, px, py)
              assigned = true
            end
          end
        end
      end

      if not assigned and stats.designated_ores > 0 and (c.has_miner or (c.id + tick) % 3 == 1) then
        if c.tool == "pickaxe" then
          local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_ore")
          if ok then
            colony.command(c.id, "gather_stone", pid, px, py)
            assigned = true
          end
        elseif c.carrying == 0 then
          local okt, tid, tx, ty = colony.find_nearest(c.x, c.y, "pickaxe")
          if okt then
            colony.command(c.id, "equip_tool", tid, tx, ty)
            assigned = true
          elseif c.tool == "none" then
            local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_ore")
            if ok then
              colony.command(c.id, "gather_stone", pid, px, py)
              assigned = true
            end
          end
        end
      end

      if not assigned and stats.designated_shrubs > 0 then
        if c.tool == "axe" or c.tool == "sword" or c.tool == "hoe" or c.tool == "none" then
          local oks, sid, sx, sy = colony.find_nearest(c.x, c.y, "designated_shrub")
          if oks then
            colony.command(c.id, "cut_shrub", sid, sx, sy)
            assigned = true
          end
        elseif c.carrying == 0 then
          local okt, tid, tx, ty = colony.find_nearest(c.x, c.y, "axe")
          if okt then
            colony.command(c.id, "equip_tool", tid, tx, ty)
            assigned = true
          end
        end
      end

      if not assigned and stats.free_farm_tasks > 0 and (c.has_farmer or (c.id + tick) % 3 == 2) then
        if c.tool == "hoe" or c.tool == "shovel" then
          local okf, fid, fx, fy = colony.find_nearest(c.x, c.y, "farm_task")
          if okf then
            colony.command(c.id, "tend_farm", fid, fx, fy)
            assigned = true
          end
        elseif c.carrying == 0 then
          local okt, tid, tx, ty = colony.find_nearest(c.x, c.y, "hoe")
          if okt then
            colony.command(c.id, "equip_tool", tid, tx, ty)
            assigned = true
          elseif c.tool == "none" then
            local okf, fid, fx, fy = colony.find_nearest(c.x, c.y, "farm_task")
            if okf then
              colony.command(c.id, "tend_farm", fid, fx, fy)
              assigned = true
            end
          end
        end
      end

      if not assigned and stats.storage_cells > 0 and stats.free_loose_items > 0 and c.carrying == 0 and (c.has_hauler or (c.id + tick) % 2 == 0) then
        local ok, iid, ix, iy = colony.find_nearest(c.x, c.y, "loose_item")
        if ok then
          colony.command(c.id, "pickup_item", iid, ix, iy)
          assigned = true
        end
      end

      if not assigned then
        local hx = c.home_x or rx
        local hy = c.home_y or ry
        if (tick + c.id * 3) % 6 ~= 0 then
          local ang = (tick * 0.34 + c.id * 2.1)
          local dist = 36 + ((c.id * 37 + tick * 17) % 105)
          colony.command(c.id, "wander", 0, hx + math.cos(ang) * dist, hy + math.sin(ang) * dist * 0.85)
        end
      end
    end
  end
end`,
  },
  {
    id: 'haul_first',
    label: 'Prioridad Total de Almacén y Obra',
    description: 'Prioriza limpiar objetos del suelo (incluidos palos), construir paredes de troncos y atender parcelas.',
    code: `-- Lua 5.5.1 · Limpieza, construcción de troncos y acarreo total sin bloqueos
function on_world_init(seed)
  colony.log("Lua 5.5.1 · Prioridad Almacén y Obra activada")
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

      if not assigned and c.carrying > 0 and stats.storage_cells > 0 then
        local ok, sid, sx, sy = colony.find_nearest(c.x, c.y, "storage_slot")
        if ok then
          colony.command(c.id, "haul_to_storage", sid, sx, sy)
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
    label: 'Cultivo y Patrulla Serena',
    description: 'Prioriza siembra/cosecha de papas y zanahorias, corte de arbustos, recolección de bayas y patrulla cercana.',
    code: `-- Lua 5.5.1 · Cultivo, corte de arbustos y patrulla serena cercana al spawn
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
