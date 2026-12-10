use std::ffi::{CStr, c_char, c_int, c_void};
use std::path::Path;

use libloading::Library;

use crate::{HsaAgent, HsaError};

const SUCCESS: i32 = 0;
const INFO_BREAK: i32 = 1;
const DEVICE_TYPE_GPU: u32 = 1;
const AGENT_INFO_NAME: u32 = 0;
const AGENT_INFO_DEVICE: u32 = 17;
const AMD_AGENT_INFO_BDFID: u32 = 0xA006;
const AMD_AGENT_INFO_UUID: u32 = 0xA011;

#[repr(C)]
#[derive(Clone, Copy)]
struct RawAgent {
    handle: u64,
}

type InitFn = unsafe extern "C" fn() -> i32;
type ShutdownFn = unsafe extern "C" fn() -> i32;
type AgentCallback = unsafe extern "C" fn(RawAgent, *mut c_void) -> i32;
type IterateAgentsFn = unsafe extern "C" fn(AgentCallback, *mut c_void) -> i32;
type AgentGetInfoFn = unsafe extern "C" fn(RawAgent, u32, *mut c_void) -> i32;

pub(crate) struct HsaApi {
    _library: Library,
    shutdown: ShutdownFn,
    iterate_agents: IterateAgentsFn,
    agent_get_info: AgentGetInfoFn,
}

impl HsaApi {
    pub(crate) fn open(path: &Path) -> Result<Self, HsaError> {
        // SAFETY: The library remains alive while the copied function pointers
        // are used, and each signature is taken from the HSA runtime headers.
        let library = unsafe { Library::new(path) }.map_err(|error| HsaError::Library {
            path: path.display().to_string(),
            message: error.to_string(),
        })?;
        let init = load_required::<InitFn>(&library, b"hsa_init\0", "hsa_init")?;
        let api = Self {
            shutdown: load_required(&library, b"hsa_shut_down\0", "hsa_shut_down")?,
            iterate_agents: load_required(&library, b"hsa_iterate_agents\0", "hsa_iterate_agents")?,
            agent_get_info: load_required(&library, b"hsa_agent_get_info\0", "hsa_agent_get_info")?,
            _library: library,
        };
        check("hsa_init", unsafe { init() })?;
        Ok(api)
    }

    pub(crate) fn agents(&self) -> Result<Vec<HsaAgent>, HsaError> {
        let mut context = AgentContext {
            get_info: self.agent_get_info,
            agents: Vec::new(),
            error: None,
        };
        let status =
            unsafe { (self.iterate_agents)(collect_agent, (&raw mut context).cast::<c_void>()) };
        if let Some(error) = context.error {
            return Err(error);
        }
        if status != SUCCESS && status != INFO_BREAK {
            return Err(HsaError::status("hsa_iterate_agents", status));
        }
        Ok(context.agents)
    }
}

impl Drop for HsaApi {
    fn drop(&mut self) {
        // SAFETY: The initialized library remains loaded until this call returns.
        let _ = unsafe { (self.shutdown)() };
    }
}

struct AgentContext {
    get_info: AgentGetInfoFn,
    agents: Vec<HsaAgent>,
    error: Option<HsaError>,
}

unsafe extern "C" fn collect_agent(agent: RawAgent, opaque: *mut c_void) -> c_int {
    // SAFETY: `opaque` points to the stack-owned context for the complete
    // synchronous `hsa_iterate_agents` call.
    let context = unsafe { &mut *opaque.cast::<AgentContext>() };
    match read_agent(context.get_info, agent) {
        Ok(Some(agent)) => context.agents.push(agent),
        Ok(None) => {}
        Err(error) => {
            context.error = Some(error);
            return INFO_BREAK;
        }
    }
    SUCCESS
}

fn read_agent(function: AgentGetInfoFn, agent: RawAgent) -> Result<Option<HsaAgent>, HsaError> {
    if required_u32(
        function,
        agent,
        AGENT_INFO_DEVICE,
        "hsa_agent_get_info:device",
    )? != DEVICE_TYPE_GPU
    {
        return Ok(None);
    }
    Ok(Some(HsaAgent {
        name: required_text(
            function,
            agent,
            AGENT_INFO_NAME,
            "hsa_agent_get_info:name",
            "agent name",
            64,
        )?,
        uuid: required_text(
            function,
            agent,
            AMD_AGENT_INFO_UUID,
            "hsa_agent_get_info:uuid",
            "agent UUID",
            21,
        )?,
        bdf_id: optional_u64(function, agent, AMD_AGENT_INFO_BDFID),
    }))
}

fn required_u32(
    function: AgentGetInfoFn,
    agent: RawAgent,
    attribute: u32,
    operation: &'static str,
) -> Result<u32, HsaError> {
    let mut value = 0_u32;
    check(operation, unsafe {
        function(agent, attribute, (&raw mut value).cast::<c_void>())
    })?;
    Ok(value)
}

fn optional_u64(function: AgentGetInfoFn, agent: RawAgent, attribute: u32) -> Option<u64> {
    let mut value = 0_u64;
    (unsafe { function(agent, attribute, (&raw mut value).cast::<c_void>()) } == SUCCESS)
        .then_some(value)
}

fn required_text(
    function: AgentGetInfoFn,
    agent: RawAgent,
    attribute: u32,
    operation: &'static str,
    field: &'static str,
    capacity: usize,
) -> Result<String, HsaError> {
    let mut value = vec![0 as c_char; capacity];
    check(operation, unsafe {
        function(agent, attribute, value.as_mut_ptr().cast::<c_void>())
    })?;
    // SAFETY: HSA string attributes are fixed-size NUL-terminated buffers and
    // the vector remains alive while the C string is decoded.
    unsafe { CStr::from_ptr(value.as_ptr()) }
        .to_str()
        .map(str::to_owned)
        .map_err(|error| HsaError::Utf8 {
            field,
            message: error.to_string(),
        })
}

fn check(operation: &'static str, status: i32) -> Result<(), HsaError> {
    (status == SUCCESS)
        .then_some(())
        .ok_or_else(|| HsaError::status(operation, status))
}

fn load_required<T: Copy>(
    library: &Library,
    symbol: &'static [u8],
    name: &'static str,
) -> Result<T, HsaError> {
    // SAFETY: Each requested type matches the corresponding HSA declaration.
    unsafe { library.get::<T>(symbol) }
        .map(|value| *value)
        .map_err(|error| HsaError::Symbol {
            name,
            message: error.to_string(),
        })
}
