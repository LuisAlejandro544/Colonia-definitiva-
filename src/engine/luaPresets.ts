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
    description: 'Pasean tranquilos y solo talan, minan menas o acarrean al almacén según tus designaciones y profesiones.',
    code: `-- IA Autónoma en Lua 5.5.1
function on_world_init(seed)
  local stats = colony.get_stats()
  colony.log("Lua 5.5.1 · " .. tostring(stats.biome) .. " · Semilla " .. tostring(seed))
end

function on_tick(dt, tick)
  local stats = colony.get_stats()
  local list = colony.get_colonists()
  local okr, rid, rx, ry = colony.find_nearest(0, 0, "refuge")

  for i = 1, #list do
    local c = list[i]
    if not c.busy then
      if c.carrying > 0 and stats.storage_cells > 0 then
        local ok, sid, sx, sy = colony.find_nearest(c.x, c.y, "storage_slot")
        if ok then colony.command(c.id, "haul_to_storage", sid, sx, sy) end
      elseif c.energy < 0.28 and okr then
        colony.command(c.id, "rest", rid, rx + 18, ry + 14)
      elseif stats.designated_trees > 0 and (c.has_lumberjack or (c.id + tick) % 3 == 0) then
        if c.tool == "none" then
          local okt, tid, tx, ty = colony.find_nearest(c.x, c.y, "tool")
          if okt then colony.command(c.id, "equip_tool", tid, tx, ty) end
        end
        local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_tree")
        if ok then colony.command(c.id, "gather_wood", pid, px, py) end
      elseif stats.designated_ores > 0 and (c.has_miner or (c.id + tick) % 3 == 1) then
        if c.tool == "none" then
          local okt, tid, tx, ty = colony.find_nearest(c.x, c.y, "tool")
          if okt then colony.command(c.id, "equip_tool", tid, tx, ty) end
        end
        local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_ore")
        if ok then colony.command(c.id, "gather_stone", pid, px, py) end
      elseif stats.storage_cells > 0 and stats.loose_items > 0 and (c.has_hauler or (c.id + tick) % 2 == 0) then
        local ok, iid, ix, iy = colony.find_nearest(c.x, c.y, "loose_item")
        if ok then colony.command(c.id, "pickup_item", iid, ix, iy) end
      elseif (tick + c.id * 3) % 5 ~= 0 and okr then
        local ang = tick * 0.28 + c.id * 2.1
        local dist = 70 + ((c.id * 37 + tick * 13) % 130)
        colony.command(c.id, "wander", 0, rx + math.cos(ang) * dist, ry + math.sin(ang) * dist * 0.85)
      end
    end
  end
end`,
  },
  {
    id: 'haul_first',
    label: 'Prioridad Total de Almacén',
    description: 'Transportadores y colonos priorizan limpiar objetos del suelo hacia las zonas de almacenamiento que dibujes.',
    code: `-- Lua 5.5.1 · Limpieza y acarreo total hacia zonas de almacenamiento
function on_world_init(seed)
  colony.log("Lua 5.5.1 · Prioridad Almacén activada")
end

function on_tick(dt, tick)
  local stats = colony.get_stats()
  local list = colony.get_colonists()
  local okr, rid, rx, ry = colony.find_nearest(0, 0, "refuge")
  for i = 1, #list do
    local c = list[i]
    if not c.busy then
      if c.carrying > 0 and stats.storage_cells > 0 then
        local ok, sid, sx, sy = colony.find_nearest(c.x, c.y, "storage_slot")
        if ok then colony.command(c.id, "haul_to_storage", sid, sx, sy) end
      elseif stats.storage_cells > 0 and stats.loose_items > 0 then
        local ok, iid, ix, iy = colony.find_nearest(c.x, c.y, "loose_item")
        if ok then colony.command(c.id, "pickup_item", iid, ix, iy) end
      elseif stats.designated_trees > 0 then
        local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_tree")
        if ok then colony.command(c.id, "gather_wood", pid, px, py) end
      elseif stats.designated_ores > 0 then
        local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_ore")
        if ok then colony.command(c.id, "gather_stone", pid, px, py) end
      elseif okr then
        local ang = tick * 0.24 + c.id * 1.9
        colony.command(c.id, "wander", 0, rx + math.cos(ang) * 95, ry + math.sin(ang) * 80)
      end
    end
  end
end`,
  },
  {
    id: 'forage_guard',
    label: 'Cosecha y Patrulla Serena',
    description: 'Combina recolección de bayas con patrulla tranquila alrededor del campamento y atención a designaciones.',
    code: `-- Lua 5.5.1 · Cosecha y patrulla serena
function on_world_init(seed)
  colony.log("Lua 5.5.1 · Cosecha y Patrulla activa")
end

function on_tick(dt, tick)
  local stats = colony.get_stats()
  local list = colony.get_colonists()
  local okr, rid, rx, ry = colony.find_nearest(0, 0, "refuge")
  for i = 1, #list do
    local c = list[i]
    if not c.busy then
      if c.carrying > 0 and stats.storage_cells > 0 then
        local ok, sid, sx, sy = colony.find_nearest(c.x, c.y, "storage_slot")
        if ok then colony.command(c.id, "haul_to_storage", sid, sx, sy) end
      elseif stats.designated_ores > 0 and c.has_miner then
        local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_ore")
        if ok then colony.command(c.id, "gather_stone", pid, px, py) end
      elseif stats.designated_trees > 0 and c.has_lumberjack then
        local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_tree")
        if ok then colony.command(c.id, "gather_wood", pid, px, py) end
      elseif c.has_farmer and stats.storage_cells > 0 then
        local ok, pid, px, py = colony.find_nearest(c.x, c.y, "berry")
        if ok then colony.command(c.id, "gather_food", pid, px, py) end
      elseif okr then
        local ang = tick * 0.35 + c.id * 1.5
        colony.command(c.id, "wander", 0, rx + math.cos(ang) * 120, ry + math.sin(ang) * 95)
      end
    end
  end
end`,
  },
];
