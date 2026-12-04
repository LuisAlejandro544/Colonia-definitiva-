-- default_colony.lua — IA Dinámica Balanceada en Lua 5.5.1 (Sin control manual de colonos)
-- Reparte dinámicamente a los colonos entre sed/hidratación en ríos, transporte físico de materiales
-- hacia obras y mesas, construcción, carpintería/cantería, tala, minería, agricultura y reforestación.

function on_world_init(seed)
  local stats = colony.get_stats()
  colony.log("Colonia Lua 5.5.1 · " .. tostring(stats.biome) .. " · Semilla " .. tostring(seed))
end

local function assign_with_tool(c, wanted_tools, find_key, cmd_name, free_only)
  for ti = 1, #wanted_tools do
    if c.tool == wanted_tools[ti] then
      local ok, id, x, y = colony.find_nearest(c.x, c.y, find_key)
      if ok then
        colony.command(c.id, cmd_name, id, x, y)
        return true
      end
      return false
    end
  end
  if c.carrying == 0 then
    for ti = 1, #wanted_tools do
      local wt = wanted_tools[ti]
      if wt ~= "none" then
        local okt, tid, tx, ty = colony.find_nearest(c.x, c.y, wt)
        if okt then
          colony.command(c.id, "equip_tool", tid, tx, ty)
          return true
        end
      end
    end
  end
  if not free_only and c.tool == "none" then
    local ok, id, x, y = colony.find_nearest(c.x, c.y, find_key)
    if ok then
      colony.command(c.id, cmd_name, id, x, y)
      return true
    end
  end
  return false
end

function on_tick(dt, tick)
  local stats = colony.get_stats()
  local list = colony.get_colonists()
  local okr, rid, rx, ry = colony.find_nearest(0, 0, "refuge")

  -- Carga laboral viva por categoría para repartir tareas sin aglomeraciones
  local active = {
    supply_build = stats.workers_supply_build or 0,
    supply_bench = stats.workers_supply_bench or 0,
    build_bench  = stats.workers_bench or 0,
    craft        = stats.workers_craft or 0,
    build_struct = stats.workers_structure or 0,
    build_door   = 0,
    build_floor  = stats.workers_floor or 0,
    build_wall   = stats.workers_build or 0,
    chop         = stats.workers_chop or 0,
    mine         = stats.workers_mine or 0,
    farm         = stats.workers_farm or 0,
    plant        = stats.workers_plant or 0,
    cut          = stats.workers_cut or 0,
    haul         = stats.workers_haul or 0,
  }

  local demand = {
    supply_build = stats.free_supply_build_jobs or 0,
    supply_bench = stats.free_supply_bench_jobs or 0,
    build_bench  = stats.free_bench_blueprints or 0,
    craft        = stats.free_craft_benches or 0,
    build_struct = stats.free_structure_blueprints or 0,
    build_door   = stats.free_door_blueprints or 0,
    build_floor  = stats.free_floor_blueprints or 0,
    build_wall   = stats.free_wall_blueprints or 0,
    chop         = stats.designated_trees or 0,
    mine         = stats.designated_ores or 0,
    farm         = stats.free_farm_tasks or 0,
    plant        = stats.free_sapling_tasks or 0,
    cut          = stats.designated_shrubs or 0,
    haul         = (stats.storage_cells > 0 and (stats.free_loose_items or 0) > 0) and stats.free_loose_items or 0,
  }

  local pending_orders = stats.free_order_targets or 0
  local leader_col = nil
  local leader_assigned = false

  for i = 1, #list do
    local c = list[i]
    if c.is_leader then
      leader_col = c
      if c.busy and c.state ~= "wander" then
        leader_assigned = true
      end
    end

    -- El Líder atiende órdenes pendientes salvo si tiene sed crítica
    if c.is_leader and pending_orders > 0 and (c.hydration or 1.0) >= 0.18 and (not c.busy or c.state == "wander") then
      local oko, oid, ox, oy = colony.find_nearest(c.x, c.y, "order_target")
      if oko then
        colony.command(c.id, "relay_order", oid, ox, oy)
        pending_orders = math.max(0, pending_orders - 1)
        leader_assigned = true
      end
    elseif not c.busy or (c.state == "wander" and (c.hydration or 1.0) < 0.25) then
      local assigned = false

      -- 0. Sed crítica (< 18%): acudir al río cercano de inmediato
      if not assigned and (c.hydration or 1.0) < 0.18 then
        local okw, wid, wx, wy = colony.find_nearest(c.x, c.y, "water")
        if okw then
          colony.command(c.id, "drink_water", wid, wx, wy)
          assigned = true
        end
      end

      -- 1. Si lleva materiales útiles encima, entregarlos directo a obra/mesa antes que a almacén
      if not assigned and c.carrying > 0 then
        if colony.try_deliver_carrying(c.id) then
          assigned = true
        elseif c.carrying_sapling and (stats.free_sapling_tasks or 0) > 0 then
          local okp, pid, px, py = colony.find_nearest(c.x, c.y, "sapling_task")
          if okp then
            colony.command(c.id, "plant_tree", pid, px, py)
            assigned = true
          end
        elseif (stats.storage_cells or 0) > 0 then
          local ok, sid, sx, sy = colony.find_nearest(c.x, c.y, "storage_slot")
          if ok then
            colony.command(c.id, "haul_to_storage", sid, sx, sy)
            assigned = true
          end
        end
      end

      -- 2. Sed moderada (< 36%) con las manos libres: beber en el río más cercano
      if not assigned and (c.hydration or 1.0) < 0.36 then
        local okw, wid, wx, wy = colony.find_nearest(c.x, c.y, "water")
        if okw then
          colony.command(c.id, "drink_water", wid, wx, wy)
          assigned = true
        end
      end

      -- 3. Dormir si la energía baja de 22%
      if not assigned and c.energy < 0.22 then
        if okr then
          colony.command(c.id, "sleep", rid, rx + 22, ry + 16)
        else
          colony.command(c.id, "sleep", 0, c.home_x, c.home_y)
        end
        assigned = true
      end

      -- 4. Selección dinámica multi-tarea ponderada por profesión, logística y carga actual
      if not assigned then
        local uncovered_tasks = 0
        for k, dcount in pairs(demand) do
          if dcount > 0 and active[k] == 0 then
            uncovered_tasks = uncovered_tasks + 1
          end
        end

        local candidates = {}
        local function add_cand(task, base_score)
          local dcount = demand[task]
          if dcount <= 0 then return end
          local act = active[task]
          local share_cap = math.max(1, math.ceil(dcount * 0.5))
          local crowd_pen = act * 28
          if act >= share_cap and uncovered_tasks > 0 then
            crowd_pen = crowd_pen + 38
          end
          local jitter = ((c.id * 7 + tick * 3) % 5)
          local score = base_score + math.min(dcount, 4) * 3 - crowd_pen + jitter
          candidates[#candidates + 1] = { task = task, score = score }
        end

        local str_b = (c.strength or 5) * 2
        local spd_b = (c.speed or 5) * 2
        local dex_b = (c.dexterity or 5) * 2

        add_cand("build_bench",  40 + ((c.has_builder or c.has_mason) and 22 or 0) + str_b)
        add_cand("craft",        39 + ((c.has_cook or c.has_builder or c.has_mason) and 22 or 0) + (c.tool == "chisel" and 12 or 0) + dex_b)
        add_cand("build_struct", 38 + ((c.has_mason or c.has_builder) and 22 or 0) + str_b)
        add_cand("build_door",   37 + (c.has_builder and 20 or 0) + str_b)
        add_cand("build_wall",   36 + (c.has_builder and 20 or 0) + str_b)
        add_cand("build_floor",  35 + (c.has_builder and 20 or 0) + str_b)
        add_cand("supply_build", 38 + (c.has_hauler and 24 or ((c.has_builder or c.has_mason) and 14 or 4)) + spd_b)
        add_cand("supply_bench", 38 + ((c.has_hauler or c.has_cook or c.has_mason) and 22 or 4) + spd_b)
        add_cand("chop",         31 + (c.has_lumberjack and 22 or 0) + (c.tool == "axe" and 14 or 0) + str_b)
        add_cand("mine",         31 + ((c.has_miner or c.has_mason) and 20 or 0) + (c.tool == "pickaxe" and 14 or 0) + str_b)
        add_cand("farm",         30 + (c.has_farmer and 22 or 0) + (c.tool == "hoe" and 12 or 0) + dex_b)
        add_cand("plant",        29 + ((c.has_lumberjack or c.has_farmer) and 20 or 0) + ((c.tool == "shovel" or c.tool == "hoe") and 10 or 0) + dex_b)
        add_cand("cut",          27 + (c.has_lumberjack and 16 or 0) + ((c.tool == "axe" or c.tool == "sword") and 8 or 0) + dex_b)
        add_cand("haul",         24 + (c.has_hauler and 20 or 0) + spd_b)

        table.sort(candidates, function(a, b) return a.score > b.score end)

        for ci = 1, #candidates do
          local t = candidates[ci].task
          if t == "supply_build" and c.carrying == 0 then
            local okj, sk, sid, iid, ix, iy = colony.find_supply_job(c.x, c.y, "build")
            if okj and colony.command_supply(c.id, sk, sid, iid, ix, iy) then
              active.supply_build = active.supply_build + 1
              assigned = true
            end
          elseif t == "supply_bench" and c.carrying == 0 then
            local okj, sk, sid, iid, ix, iy = colony.find_supply_job(c.x, c.y, "bench")
            if okj and colony.command_supply(c.id, sk, sid, iid, ix, iy) then
              active.supply_bench = active.supply_bench + 1
              assigned = true
            end
          elseif t == "build_bench" then
            local okb, bid, bx, by = colony.find_nearest(c.x, c.y, "bench_blueprint")
            if okb then
              colony.command(c.id, "build_bench", bid, bx, by)
              active.build_bench = active.build_bench + 1
              assigned = true
            end
          elseif t == "craft" then
            if (stats.free_mason_craft_benches or 0) > 0 and (c.has_mason or c.tool == "chisel" or (stats.free_carpenter_craft_benches or 0) == 0) then
              if assign_with_tool(c, { "chisel", "none" }, "mason_craft_bench", "craft_carpenter", false) then
                active.craft = active.craft + 1
                assigned = true
              end
            end
            if not assigned then
              local okc, bid, bx, by = colony.find_nearest(c.x, c.y, "craft_bench")
              if okc then
                colony.command(c.id, "craft_carpenter", bid, bx, by)
                active.craft = active.craft + 1
                assigned = true
              end
            end
          elseif t == "build_struct" then
            local oks, sid, sx, sy = colony.find_nearest(c.x, c.y, "structure_blueprint")
            if oks then
              colony.command(c.id, "build_structure", sid, sx, sy)
              active.build_struct = active.build_struct + 1
              assigned = true
            end
          elseif t == "build_door" then
            local okd, did, dx, dy = colony.find_nearest(c.x, c.y, "door_blueprint")
            if okd then
              colony.command(c.id, "build_wall", did, dx, dy)
              active.build_door = active.build_door + 1
              active.build_wall = active.build_wall + 1
              assigned = true
            end
          elseif t == "build_floor" then
            local okfl, flid, flx, fly = colony.find_nearest(c.x, c.y, "floor_blueprint")
            if okfl then
              colony.command(c.id, "build_floor", flid, flx, fly)
              active.build_floor = active.build_floor + 1
              assigned = true
            end
          elseif t == "build_wall" then
            local okw, wid, wx, wy = colony.find_nearest(c.x, c.y, "wall_blueprint")
            if okw then
              colony.command(c.id, "build_wall", wid, wx, wy)
              active.build_wall = active.build_wall + 1
              assigned = true
            end
          elseif t == "chop" then
            if assign_with_tool(c, { "axe" }, "designated_tree", "gather_wood", false) then
              active.chop = active.chop + 1
              assigned = true
            end
          elseif t == "mine" then
            if assign_with_tool(c, { "pickaxe", "chisel" }, "designated_ore", "gather_stone", false) then
              active.mine = active.mine + 1
              assigned = true
            end
          elseif t == "farm" then
            if assign_with_tool(c, { "hoe", "shovel" }, "farm_task", "tend_farm", false) then
              active.farm = active.farm + 1
              assigned = true
            end
          elseif t == "plant" then
            if assign_with_tool(c, { "shovel", "hoe" }, "sapling_task", "plant_tree", false) then
              active.plant = active.plant + 1
              assigned = true
            end
          elseif t == "cut" then
            if assign_with_tool(c, { "axe", "sword", "hoe" }, "designated_shrub", "cut_shrub", false) then
              active.cut = active.cut + 1
              assigned = true
            end
          elseif t == "haul" and c.carrying == 0 then
            local ok, iid, ix, iy = colony.find_nearest(c.x, c.y, "loose_item")
            if ok then
              colony.command(c.id, "pickup_item", iid, ix, iy)
              active.haul = active.haul + 1
              assigned = true
            end
          end
          if assigned then
            if c.is_leader then
              leader_assigned = true
            elseif c.state ~= "drink_water" then
              pending_orders = pending_orders + 1
            end
            break
          end
        end
      end

      if assigned and c.is_leader then
        leader_assigned = true
      end

      -- 5. Paseo tranquilo por defecto cuando no hay órdenes pendientes
      if not assigned and not c.busy then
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

  -- Si algún colono posterior recibió orden en este tick y el Líder quedó paseando sin tarea, acude al instante
  if leader_col and not leader_assigned and pending_orders > 0 and (leader_col.hydration or 1.0) >= 0.18 then
    local oko, oid, ox, oy = colony.find_nearest(leader_col.x, leader_col.y, "order_target")
    if oko then
      colony.command(leader_col.id, "relay_order", oid, ox, oy)
    end
  end
end
