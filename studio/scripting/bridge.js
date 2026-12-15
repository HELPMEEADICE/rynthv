// Stable handles preserve object identity and prevent cyclic JSON snapshots.
const __handles = [SV];
const __handleIds = new Map([[SV, 0]]);
function __pack(value) {
  if (value == null) return null;
  if (__bridgeKind(value) || value === __mainEditor || value === __arrangement ||
      value instanceof CoordinateSystem || value instanceof EditorView || value instanceof Selection) {
    if (!__handleIds.has(value)) __handleIds.set(value, __handles.push(value) - 1);
    const members = __bridgeMembers(value);
    const fields = {};
    for (const name of members) if (typeof value[name] !== 'function') fields[name] = value[name];
    return {handle: __handleIds.get(value), methods: members.filter(k => typeof value[k] === 'function'), fields};
  }
  if (Array.isArray(value)) return value.map(__pack);
  if (typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k,v]) => [k,__pack(v)]));
  return value;
}
function __unpack(value) {
  if (value == null || typeof value !== 'object') return value;
  if (Object.hasOwn(value, '__object')) return __handles[value.__object];
  if (Object.hasOwn(value, '__callback')) return (...args) => __callLua(value.__callback, args);
  if (Array.isArray(value)) return value.map(__unpack);
  return Object.fromEntries(Object.entries(value).map(([k,v]) => [k,__unpack(v)]));
}
function __dispatchLua({id, method, args}) {
  if (method === undefined) return __pack(SV);
  const object = __handles[id];
  if (!__bridgeMembers(object).includes(method)) throw new TypeError('Unknown editor method');
  return __pack(__luaCall(object, method, Array.isArray(args) ? args.map(__unpack) : []));
}
function __callLua(name, args) {
  return __unpack(__luaInvoke({name, args:args.map(__pack)}));
}
function getClientInfo(){return __callLua('getClientInfo', []);}
function getTranslations(lang){return __callLua('getTranslations', [lang]);}
function getSidePanelSectionState(){return __callLua('getSidePanelSectionState', []);}
function main(){return __callLua('main', []);}
