use clap::App;
mod common;
mod relay_server;
use flexi_logger::*;
use hbb_common::{config::RELAY_PORT, ResultType};
use relay_server::*;
mod version;

fn main() -> ResultType<()> {
    common::anchor_to_exe_dir();
    let _logger = common::init_file_logger("hbbr")?;
    let args = format!(
        "-b, --bind=[IP] 'Sets the IP address to bind to (default: all interfaces)'
        -p, --port=[NUMBER(default={RELAY_PORT})] 'Sets the listening port'
        -k, --key=[KEY] 'Only allow the client with the same key'
        , --relay-key-mode=[MODE] 'Licence-key mismatch: \"enforce\" (default) rejects, \"warn\" only logs'
        , --relay-key-extra-fp=[FPS] 'Comma separated key fingerprints served even though they do not match the configured key'
        ",
    );
    let matches = App::new("hbbr")
        .version(version::VERSION)
        .author("Purslane Ltd. <info@rustdesk.com>")
        .about("RustDesk Relay Server")
        .args_from_usage(&args)
        .get_matches();
    // Publish the key-handling switches through the shared arg store so the
    // relay loop reads them the same way it reads every other setting.
    for name in ["relay-key-mode", "relay-key-extra-fp"] {
        if let Some(v) = matches.value_of(name) {
            common::set_arg(name, v);
        }
    }
    if let Ok(v) = ini::Ini::load_from_file(".env") {
        if let Some(section) = v.section(None::<String>) {
            section.iter().for_each(|(k, v)| common::set_arg(k, v));
        }
    }
    let mut port = RELAY_PORT;
    if let Some(v) = common::get_arg_opt("PORT") {
        let v: i32 = v.parse().unwrap_or_default();
        if v > 0 {
            port = v + 1;
        }
    }
    let bind = matches
        .value_of("bind")
        .map(str::to_owned)
        .unwrap_or_else(|| common::get_arg("BIND"));
    let bind_addr = common::parse_bind_address(&bind)?;
    let key = matches
        .value_of("key")
        .map(str::to_owned)
        .unwrap_or_else(|| common::get_arg("KEY"));
    start_with_bind(
        bind_addr,
        matches.value_of("port").unwrap_or(&port.to_string()),
        &key,
    )?;
    Ok(())
}
