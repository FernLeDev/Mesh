use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use mesh_monitor::sample_local_resources;
use mesh_node::LocalNode;
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(name = "mesh", version, about = "Inspect and manage a local MESH node")]
struct Cli {
    #[arg(long, global = true, env = "MESH_DATA_DIR")]
    data_dir: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show local identity, persistence and network implementation status.
    Status,
    /// Show the node's cryptographic identity.
    Identity,
    /// Sample local CPU and memory information.
    Resources,
    /// Start authenticated peer networking and LAN discovery.
    Network,
    /// List peer state available to this short-lived CLI process.
    Peers,
    /// List locally persisted task records.
    Tasks,
    /// Inspect a locally persisted task by UUID.
    Task { id: String },
}

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("mesh: {error:#}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<()> {
    let cli = Cli::parse();
    let data_dir = cli.data_dir.unwrap_or_else(default_data_dir);
    let node = LocalNode::open(&data_dir).context("opening local node state")?;

    match cli.command {
        Command::Status => {
            println!("Node identity: {}", node.peer_id());
            println!("Identity file: {}", node.identity_path().display());
            println!("Local state:   {}", node.state_store_path().display());
            println!("Network:       available via `mesh network` (not running)");
            println!("Daemon:        not running (desktop API not implemented)");
            println!("Tasks stored:  {}", node.task_count()?);
        }
        Command::Identity => {
            println!("Peer ID: {}", node.peer_id());
            println!("Public key: Ed25519");
            println!("Secret key: stored locally; never displayed");
        }
        Command::Resources => {
            let sample = sample_local_resources();
            println!("CPU usage:      {:.1}%", sample.cpu_usage_percent);
            println!("Logical threads: {}", sample.logical_cpu_threads);
            println!("Memory total:   {}", format_bytes(sample.total_memory_bytes));
            println!("Memory free:    {}", format_bytes(sample.available_memory_bytes));
            println!("Note: resource contribution limits are not implemented; no remote work is run.");
        }
        Command::Network => mesh_network::run(node.libp2p_keypair()).await?,
        Command::Peers => println!("This CLI invocation has no running peer session. Start `mesh network` to discover LAN peers."),
        Command::Tasks => {
            let tasks = node.tasks()?;
            if tasks.is_empty() {
                println!("No local task records.");
            } else {
                for (id, state, attempt) in tasks {
                    println!("{id}  {state}  attempt={attempt}");
                }
            }
        }
        Command::Task { id } => match node.task_state(&id)? {
            Some((state, attempt)) => println!("{id}\nstate: {state}\nattempt: {attempt}"),
            None => anyhow::bail!("task not found: {id}"),
        },
    }
    Ok(())
}

fn default_data_dir() -> PathBuf {
    std::env::var_os("MESH_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| {
        std::env::var_os("HOME").map(PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
            .join(".mesh")
    })
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}
