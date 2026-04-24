use clap::Parser;
use cli::Cli;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::app::App;
use crate::storage::Storage;

mod action;
mod app;
mod cli;
mod components;
mod config;
mod errors;
mod logging;
mod system_config;
mod tui;
use system_config::SystemConfig;
mod models;
mod storage;

// for build (etcd client)
// PB_REL="https://github.com/protocolbuffers/protobuf/releases"
// curl -LO $PB_REL/download/v25.3/protoc-25.3-linux-x86_64.zip
// unzip protoc-25.3-linux-x86_64.zip -d $HOME/.local

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    crate::errors::init()?;
    crate::logging::init()?;

    let args = Cli::parse();
    let system_config = SystemConfig::load()?;
    let backend = storage::create(&system_config).await?;
    let storage: Arc<Mutex<Box<dyn Storage>>> = Arc::new(Mutex::new(backend));

    let mut app = App::new(args.tick_rate, args.frame_rate, system_config, storage)?;
    app.run().await?;
    Ok(())
}
