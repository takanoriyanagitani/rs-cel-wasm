use cel::{Context, Program, Value as CelValueEnum};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

pub struct CelValue(pub CelValueEnum);

impl From<CelValue> for Value {
    fn from(wrapper_cel_value: CelValue) -> Self {
        let cel_value = wrapper_cel_value.0;
        match cel_value {
            CelValueEnum::Null => Value::Null,
            CelValueEnum::Bool(b) => Value::Bool(b),
            CelValueEnum::Int(i) => serde_json::json!(i),
            CelValueEnum::UInt(u) => serde_json::json!(u),
            CelValueEnum::Float(f) => serde_json::json!(f),
            CelValueEnum::String(s) => Value::String(s.to_string()),
            CelValueEnum::Bytes(b) => Value::String(String::from_utf8_lossy(&b).to_string()),
            CelValueEnum::List(list) => {
                let values: &[CelValueEnum] = &list;
                Value::Array(values.iter().map(|v| CelValue(v.clone()).into()).collect())
            }
            CelValueEnum::Map(map_obj) => {
                let mut json_map = Map::new();
                for (key, val) in map_obj.map.iter() {
                    let cel_key_value: CelValueEnum = key.into();

                    let key_str = match cel_key_value {
                        CelValueEnum::String(s) => s.to_string(),
                        _ => format!("{:?}", cel_key_value),
                    };
                    json_map.insert(key_str, CelValue(val.clone()).into());
                }
                Value::Object(json_map)
            }
            cel_value => Value::String(format!("{:?}", cel_value)),
        }
    }
}

static I_JSON: RwLock<[u8; 65536]> = RwLock::new([0; 65536]);
static O_JSON: RwLock<[u8; 65536]> = RwLock::new([0; 65536]);

static INPUT_JSON_LEN: RwLock<usize> = RwLock::new(0);

static PARSED: RwLock<Value> = RwLock::new(Value::Null);

static COMPILED_PROGRAMS: LazyLock<RwLock<HashMap<u32, Program>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));
static NEXT_PROGRAM_ID: LazyLock<RwLock<u32>> = LazyLock::new(|| RwLock::new(1));

pub fn _slice_size(s: &[u8]) -> usize {
    s.len()
}

pub fn _i_size() -> Result<usize, &'static str> {
    let guard = I_JSON
        .try_read()
        .map_err(|_| "unable to read lock the input")?;
    let s: &[u8] = guard.as_slice();
    Ok(_slice_size(s))
}

pub fn _o_size() -> Result<usize, &'static str> {
    let guard = O_JSON
        .try_read()
        .map_err(|_| "unable to read lock the input")?;
    let s: &[u8] = guard.as_slice();
    Ok(_slice_size(s))
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn i_size() -> i64 {
    _i_size().map(|u| u as i64).unwrap_or(-1)
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn o_size() -> i64 {
    _o_size().map(|u| u as i64).unwrap_or(-1)
}

pub fn _i_ptr() -> Result<*const u8, &'static str> {
    let guard = I_JSON
        .try_read()
        .map_err(|_| "unable to read lock the input")?;
    let s: &[u8] = guard.as_slice();
    Ok(s.as_ptr())
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn i_ptr() -> *const u8 {
    _i_ptr().unwrap_or(std::ptr::null())
}

pub fn _o_ptr() -> Result<*const u8, &'static str> {
    let guard = O_JSON
        .try_read()
        .map_err(|_| "unable to read lock the input")?;
    let s: &[u8] = guard.as_slice();
    Ok(s.as_ptr())
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn o_ptr() -> *const u8 {
    _o_ptr().unwrap_or(std::ptr::null())
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn set_input_len(len: i64) {
    if let Ok(mut guard) = INPUT_JSON_LEN.try_write() {
        *guard = len as usize;
    }
}

pub fn _is_null() -> Result<bool, &'static str> {
    let guard = PARSED
        .try_read()
        .map_err(|_| "unable to read lock the input")?;
    let s: &Value = &guard;
    Ok(s.is_null())
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn is_null() -> bool {
    _is_null().unwrap_or_default()
}

pub fn _parse(s: &[u8]) -> Result<Value, &'static str> {
    serde_json::from_slice(s).map_err(|_| "invalid json")
}

pub fn _input2parsed() -> Result<Value, &'static str> {
    let i_json_guard = I_JSON
        .try_read()
        .map_err(|_| "unable to read lock the input")?;
    let input_len_guard = INPUT_JSON_LEN
        .try_read()
        .map_err(|_| "unable to read lock the input len")?;

    let s: &[u8] = &i_json_guard.as_slice()[0..*input_len_guard];
    let v: Value = _parse(s)?;
    Ok(v)
}

pub fn _parse_input() -> Result<(), &'static str> {
    let parsed: Value = _input2parsed()?;
    let mut guard = PARSED.try_write().map_err(|_| "unable to write lock")?;
    let mp: &mut Value = &mut guard;
    *mp = parsed;
    Ok(())
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn parse_input() -> bool {
    _parse_input().map(|_| true).unwrap_or_default()
}

pub fn _serialize_parsed() -> Result<usize, &'static str> {
    let parsed_guard = PARSED
        .try_read()
        .map_err(|_| "unable to read lock the parsed value")?;
    let serialized_vec =
        serde_json::to_vec(&*parsed_guard).map_err(|_| "unable to serialize parsed value")?;
    let len = serialized_vec.len();

    let mut o_json_guard = O_JSON
        .try_write()
        .map_err(|_| "unable to write lock the output")?;

    if len > o_json_guard.len() {
        return Err("serialized data too large for output buffer");
    }

    o_json_guard[..len].copy_from_slice(&serialized_vec);
    Ok(len)
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn serialize_parsed() -> i64 {
    _serialize_parsed().map(|u| u as i64).unwrap_or(-1)
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn compile_expr(len: i64) -> u32 {
    let i_json_guard = match I_JSON.try_read() {
        Ok(guard) => guard,
        Err(_) => return 0,
    };
    let s: &[u8] = &i_json_guard.as_slice()[0..len as usize];

    let expr_str = match std::str::from_utf8(s) {
        Ok(s) => s,
        Err(_) => return 0,
    };

    let program = match Program::compile(expr_str) {
        Ok(p) => p,
        Err(_) => return 0,
    };

    let mut id_guard = match NEXT_PROGRAM_ID.try_write() {
        Ok(g) => g,
        Err(_) => return 0,
    };
    let new_id = *id_guard;

    let mut programs_guard = match COMPILED_PROGRAMS.try_write() {
        Ok(g) => g,
        Err(_) => return 0,
    };

    programs_guard.insert(new_id, program);
    *id_guard += 1;

    new_id
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn unregister_program(program_id: u32) -> bool {
    let mut programs_guard = match COMPILED_PROGRAMS.try_write() {
        Ok(g) => g,
        Err(_) => return false,
    };
    programs_guard.remove(&program_id).is_some()
}

pub fn _eval_compiled(program_id: u32) -> Result<usize, &'static str> {
    let parsed_guard = PARSED
        .try_read()
        .map_err(|_| "unable to read lock the parsed value")?;

    // Create and populate CEL context from parsed JSON
    let mut context = Context::default();
    super::register_custom_functions(&mut context);

    if let Value::Object(map) = &*parsed_guard {
        for (key, value) in map {
            context
                .add_variable(key, value.clone())
                .map_err(|_| "failed to add variable to context")?;
        }
    } else {
        return Err("parsed JSON is not an object, cannot create context");
    }

    let programs_guard = COMPILED_PROGRAMS
        .try_read()
        .map_err(|_| "unable to read lock compiled programs")?;

    let program = match programs_guard.get(&program_id) {
        Some(p) => p,
        None => return Err("program not found for given ID"),
    };

    let result_cel_value = program
        .execute(&context)
        .map_err(|_| "CEL evaluation failed")?;

    // Convert result back to serde_json::Value and serialize
    let result_value: Value = CelValue(result_cel_value).into();
    let serialized_vec =
        serde_json::to_vec(&result_value).map_err(|_| "unable to serialize evaluation result")?;
    let len = serialized_vec.len();

    let mut o_json_guard = O_JSON
        .try_write()
        .map_err(|_| "unable to write lock the output")?;

    if len > o_json_guard.len() {
        return Err("serialized data too large for output buffer");
    }

    o_json_guard[..len].copy_from_slice(&serialized_vec);
    Ok(len)
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn eval_compiled(program_id: u32) -> i64 {
    _eval_compiled(program_id).map(|u| u as i64).unwrap_or(-1)
}
