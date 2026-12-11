//! The `mesh-moa` plugin binary. The Mesh host spawns this per the
//! `command` in `plugin.toml` and hands it the plugin stream through the
//! environment; `PluginRuntime::run` performs that handshake.
use std::process::ExitCode;

fn main() -> ExitCode {
    init_tracing();
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("mesh-moa: failed to start tokio runtime: {error:#}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(mesh_llm_moa_plugin::run_standalone()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("mesh-moa: {error:#}");
            ExitCode::FAILURE
        }
    }
}

/// An external plugin has no host tracing subscriber and the plugin protocol
/// does not forward log events, so write the committee's warnings to stderr,
/// which the host inherits, keeping capture failures visible on the node
/// console the way the in-process builtin's dashboard warnings did.
fn init_tracing() {
    use tracing_subscriber::EnvFilter;
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        EnvFilter::new("mesh_llm_moa_plugin=warn,mesh_mixture_of_agents=info,warn")
    });
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init();
}
