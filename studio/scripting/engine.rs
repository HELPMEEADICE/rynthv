use boa_engine::{
    Context, JsNativeError, JsResult, JsString, JsValue, NativeFunction, Source, js_string,
};
use std::{
    cell::RefCell,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
#[path = "lua_host.rs"]
mod lua_host;

type Request = Box<dyn FnMut(&str) -> Result<String, String>>;
struct Host {
    request: RefCell<Request>,
    cancel: Arc<AtomicBool>,
}

fn request(_: &JsValue, args: &[JsValue], ctx: &mut Context) -> JsResult<JsValue> {
    let text = args
        .first()
        .and_then(JsValue::as_string)
        .ok_or_else(|| JsNativeError::typ().with_message("Expected an editor request"))?
        .to_std_string_escaped();
    let host = ctx.get_data::<Host>().expect("registered editor host");
    if host.cancel.load(Ordering::Acquire) {
        return Err(JsNativeError::error().with_message("Script stopped").into());
    }
    let mut callback = host
        .request
        .try_borrow_mut()
        .map_err(|_| JsNativeError::error().with_message("Recursive editor request"))?;
    let result =
        callback(&text).unwrap_or_else(|error| serde_json::json!({"error":error}).to_string());
    Ok(JsString::from(result).into())
}

pub struct Engine {
    context: Context,
}
impl Engine {
    pub fn new(
        cancel: Arc<AtomicBool>,
        callback: impl FnMut(&str) -> Result<String, String> + 'static,
    ) -> Result<Self, String> {
        let mut context = Context::default();
        context
            .runtime_limits_mut()
            .set_loop_iteration_limit(10_000_000);
        context.runtime_limits_mut().set_recursion_limit(256);
        context.insert_data(Host {
            request: RefCell::new(Box::new(callback)),
            cancel,
        });
        context
            .register_global_builtin_callable(
                js_string!("__host"),
                1,
                NativeFunction::from_fn_ptr(request),
            )
            .map_err(|e| e.to_string())?;
        Ok(Self { context })
    }

    pub fn eval(&mut self, source: &str, name: &str) -> Result<String, String> {
        if source.len() > 64 * 1024 * 1024 {
            return Err("Script input exceeds 64 MiB".into());
        }
        if self
            .context
            .get_data::<Host>()
            .unwrap()
            .cancel
            .load(Ordering::Acquire)
        {
            return Err("Script stopped".into());
        }
        let value = self
            .context
            .eval(Source::from_bytes(source))
            .map_err(|e| format!("{name}: {e}"))?;
        self.context
            .run_jobs()
            .map_err(|e| format!("{name}: {e}"))?;
        value
            .to_string(&mut self.context)
            .map(|s| s.to_std_string_escaped())
            .map_err(|e| format!("{name}: {e}"))
    }
    pub fn load(&mut self, source: &str, path: &Path) -> Result<(), String> {
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("lua"))
        {
            lua_host::load(&mut self.context, source, path)
        } else {
            self.eval(source, &path.to_string_lossy()).map(drop)
        }
    }
}
