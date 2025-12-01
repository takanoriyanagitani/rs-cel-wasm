mod core;
pub use crate::core::*;

use cel::Context;

#[cfg(feature = "example-identity-fn")]
use cel::{FunctionContext, ResolveResult, Value as CelValueEnum};

#[cfg(feature = "example-identity-fn")]
fn cel_identity(_ftx: &FunctionContext, arg: CelValueEnum) -> ResolveResult {
    arg.into()
}

#[allow(unused_variables)]
pub fn register_custom_functions(context: &mut Context) {
    #[cfg(feature = "example-identity-fn")]
    context.add_function("identity", cel_identity);
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn is_regex_enabled() -> bool {
    #[cfg(feature = "regex-support")]
    {
        true
    }
    #[cfg(not(feature = "regex-support"))]
    {
        false
    }
}
