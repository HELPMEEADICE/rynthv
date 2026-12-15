debug.sethook(__tick, "", 10000)
debug = nil
local handles, objects, callbacks = {}, {}, {}
local function encode(v, depth)
    if depth > 64 then error("Lua value is nested too deeply") end
    if type(v) == "function" then
        callbacks[#callbacks + 1] = v
        return {__callback = #callbacks}
    end
    if type(v) ~= "table" then return v end
    if objects[v] then return {__object = objects[v]} end
    local copy = {}
    for k, item in pairs(v) do copy[k] = encode(item, depth + 1) end
    return copy
end
local function decode(v)
    if type(v) ~= "table" then return v end
    if v.handle and v.methods then
        local id = v.handle
        if handles[id] then return handles[id] end
        local object = v.fields or {}
        handles[id], objects[object] = object, id
        for _, name in ipairs(v.methods) do
            object[name] = function(...)
                local args = {...}
                if args[1] == object then table.remove(args, 1) end
                return decode(__editor({id=id,method=name,args=encode(args, 0)}))
            end
        end
        return object
    end
    for k, item in pairs(v) do v[k] = decode(item) end
    return v
end
SV = decode(__editor({id=0}))
function __invoke(call)
    local fn = type(call.name) == "number" and callbacks[call.name] or _G[call.name]
    if not fn and call.name == "getTranslations" then return {} end
    if type(fn) ~= "function" then error("Missing Lua entry point " .. tostring(call.name)) end
    return encode(fn(table.unpack(decode(call.args))), 0)
end
