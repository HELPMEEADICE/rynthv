//! Keep one editor object graph in Boa. Lua accesses it through scoped calls
//! so no pointer into either VM can outlive its parent invocation.
use super::*;
use omnilua::{Lua, LuaError, LuaSerdeExt, Value};
use std::rc::Rc;
type Vm = Rc<Lua>;

fn with_editor<T>(
    lua: &Lua,
    ctx: &mut Context,
    run: impl FnOnce() -> omnilua::Result<T>,
) -> omnilua::Result<T> {
    lua.scope(|scope| {
        let bridge = scope.create_function_mut(lua, |lua, input: Value| {
            let args: serde_json::Value = lua.from_value(input)?;
            let mut call = || -> JsResult<serde_json::Value> {
                let dispatch = ctx
                    .global_object()
                    .get(js_string!("__dispatchLua"), ctx)?
                    .as_callable()
                    .ok_or_else(|| JsNativeError::typ().with_message("Missing Lua dispatcher"))?;
                let input = JsValue::from_json(&args, ctx)?;
                let result = dispatch.call(&JsValue::undefined(), &[input], ctx)?;
                Ok(result.to_json(ctx)?.unwrap_or_default())
            };
            let output = call().map_err(|e| LuaError::runtime(format_args!("{e}")))?;
            lua.to_value(&output)
        })?;
        let globals = lua.globals();
        let previous: Value = globals.get("__editor")?;
        globals.set("__editor", bridge)?;
        let result = run();
        globals.set("__editor", previous)?;
        result
    })
}
fn invoke(_: &JsValue, args: &[JsValue], ctx: &mut Context) -> JsResult<JsValue> {
    let lua = ctx.get_data::<Vm>().unwrap().clone();
    let json = args
        .first()
        .ok_or_else(|| JsNativeError::typ().with_message("Missing Lua invocation"))?
        .to_json(ctx)?
        .unwrap_or_default();
    let output: serde_json::Value = with_editor(&lua, ctx, || {
        let invoke: omnilua::Function = lua.globals().get("__invoke")?;
        let result: Value = invoke.call(lua.to_value(&json)?)?;
        lua.from_value(result)
    })
    .map_err(|e| JsNativeError::error().with_message(e.to_string()))?;
    JsValue::from_json(&output, ctx)
}
pub(super) fn load(ctx: &mut Context, source: &str, path: &Path) -> Result<(), String> {
    let lua = Rc::new(Lua::new());
    let cancel = ctx.get_data::<Host>().unwrap().cancel.clone();
    let tick = lua
        .create_function(move |_, (): ()| {
            if cancel.load(Ordering::Acquire) {
                return Err(LuaError::runtime(format_args!("Script stopped")).into());
            }
            Ok(())
        })
        .map_err(|e| e.to_string())?;
    lua.globals()
        .set("__tick", tick)
        .map_err(|e| e.to_string())?;
    ctx.insert_data(lua.clone());
    ctx.register_global_builtin_callable(
        js_string!("__luaInvoke"),
        1,
        NativeFunction::from_fn_ptr(invoke),
    )
    .map_err(|e| e.to_string())?;
    ctx.eval(Source::from_bytes(include_str!("bridge.js")))
        .map_err(|e| e.to_string())?;
    with_editor(&lua, ctx, || {
        lua.load(include_str!("bridge.lua")).exec()?;
        lua.load(source)
            .set_name(path.to_string_lossy().as_bytes())
            .exec()
    })
    .map_err(|e| format!("{}: {e}", path.display()))
}
