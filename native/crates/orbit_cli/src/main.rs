use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use orbit_agent::{AgentMode, AgentRuntimeWorker, RuntimeCommandResult, RuntimeWorkerConfig};
use orbit_core::{APP_NAME, VERSION};
use orbit_store::OrbitStore;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Parser, Debug)]
#[command(name = "orbit", version = VERSION, about = "Orbit local-first agent CLI")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Debug)]
enum Command {
    Chat,
    Ask { prompt: String },
    Plan { prompt: String },
    Agent { prompt: String },
    Queue { prompt: String },
    Sessions,
    Models,
    Providers,
    Status,
    Skills,
    Mcp,
}

struct RuntimeHandle {
    worker: AgentRuntimeWorker,
}

impl RuntimeHandle {
    fn open() -> Result<Self> {
        let profile = profile_path()?;
        std::fs::create_dir_all(&profile)
            .with_context(|| format!("cannot create Orbit profile {}", profile.display()))?;
        let store = Arc::new(OrbitStore::open(profile.join("orbit.sqlite"))?);
        let worker =
            AgentRuntimeWorker::start_default_with_store(store, RuntimeWorkerConfig::new(32, 128))?;
        let skills_root = std::env::current_dir()?.join(".agents").join("skills");
        if skills_root.is_dir() {
            worker
                .cli_client()
                .configure_skill_roots(vec![skills_root])?;
        }
        Ok(Self { worker })
    }

    fn inspect(&self) -> Result<orbit_agent::RuntimeReadModel> {
        Ok(self.worker.cli_client().inspect()?)
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("orbit: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        None => run_chat(),
        Some(Command::Chat) => run_chat(),
        Some(Command::Ask { prompt }) => run_prompt(AgentMode::Ask, prompt),
        Some(Command::Plan { prompt }) => run_prompt(AgentMode::Plan, prompt),
        Some(Command::Agent { prompt }) => run_prompt(AgentMode::Agent, prompt),
        Some(Command::Queue { prompt }) => run_prompt(AgentMode::Queue, prompt),
        Some(Command::Sessions) => print_sessions(),
        Some(Command::Models) => print_models(),
        Some(Command::Providers) => print_providers(),
        Some(Command::Status) => print_status(),
        Some(Command::Skills) => print_skills(),
        Some(Command::Mcp) => print_mcp(),
    }
}

fn run_prompt(mode: AgentMode, prompt: String) -> Result<()> {
    let handle = RuntimeHandle::open()?;
    let client = handle.worker.cli_client();
    let session = client.create_session(mode)?;
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("system clock before Unix epoch")?
        .as_millis() as u64;
    match client.submit_prompt(Some(session), prompt, now_ms)? {
        RuntimeCommandResult::PromptAccepted {
            session_id,
            turn_id,
            task_id,
        } => {
            println!(
                "{APP_NAME} session={} turn={} task={:?} accepted; provider dispatch is explicit",
                session_id.0, turn_id.0, task_id
            );
        }
        result => println!("{result:?}"),
    }
    print_runtime_events(&client)?;
    Ok(())
}

fn print_runtime_events(client: &orbit_agent::CliRuntimeClient) -> Result<()> {
    let batch = client.drain_events(128)?;
    if batch.snapshot_required {
        println!("runtime_snapshot_required=true");
    }
    for event in batch.events {
        println!("runtime_event={event:?}");
    }
    Ok(())
}

fn run_chat() -> Result<()> {
    let handle = RuntimeHandle::open()?;
    let client = handle.worker.cli_client();
    let mut session = client.create_session(AgentMode::Ask)?;
    println!("Orbit chat; /help, /status, /skills, /mcp, /stop, /exit");
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines() {
        let line = line?;
        let command = line.trim();
        match command {
            "/exit" | "/stop" => break,
            "/help" => println!(
                "/help /new /history /model /mode /context /tasks /status /diff /approve /deny /undo /skills /mcp /stop /exit"
            ),
            "/status" => {
                let read_model = handle.inspect()?;
                println!(
                    "sessions={} journal={} checkpoints={}",
                    read_model.sessions.len(),
                    read_model.journal_entries,
                    read_model.checkpoint_entries
                );
            }
            "/skills" => print_skills()?,
            "/mcp" => print_mcp()?,
            "/new" => {
                session = client.create_session(AgentMode::Ask)?;
                println!("session={}", session.0);
            }
            command
                if command == "/history"
                    || command == "/model"
                    || command == "/context"
                    || command == "/tasks"
                    || command == "/diff"
                    || command == "/approve"
                    || command == "/deny"
                    || command == "/undo" =>
            {
                println!("unavailable: {command} is not wired to the CLI runtime");
            }
            "/mode" => {
                println!("unavailable: /mode requires one of ask, agent, plan, queue");
            }
            command if command.starts_with("/mode ") => {
                let value = command[6..].trim();
                let mode = match value.to_ascii_lowercase().as_str() {
                    "ask" => AgentMode::Ask,
                    "agent" => AgentMode::Agent,
                    "plan" => AgentMode::Plan,
                    "queue" => AgentMode::Queue,
                    _ => {
                        println!("unavailable: unsupported mode {value}");
                        print!("orbit> ");
                        stdout.flush()?;
                        continue;
                    }
                };
                client.set_mode(session, mode)?;
                println!("mode={mode:?}");
            }
            command if command == "/skill" || command == "/skills activate" => {
                println!("unavailable: /skill requires a skill identity");
            }
            command
                if command.starts_with("/skill ") || command.starts_with("/skills activate ") =>
            {
                let identity = command
                    .strip_prefix("/skill ")
                    .or_else(|| command.strip_prefix("/skills activate "))
                    .unwrap_or_default()
                    .trim();
                println!("{:?}", client.activate_skill(identity.to_owned())?);
            }
            command if command.starts_with('/') => {
                println!("unavailable: unsupported slash command {command}");
            }
            prompt if !prompt.is_empty() => {
                let now_ms = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as u64;
                println!(
                    "{:?}",
                    client.submit_prompt(Some(session), prompt.to_owned(), now_ms)?
                );
                print_runtime_events(&client)?;
            }
            _ => {}
        }
        print!("orbit> ");
        stdout.flush()?;
    }
    Ok(())
}

fn print_status() -> Result<()> {
    let handle = RuntimeHandle::open()?;
    let read_model = handle.inspect()?;
    println!(
        "identity={APP_NAME} sessions={} models={} tasks={} journal={} checkpoints={}",
        read_model.sessions.len(),
        read_model.models.len(),
        read_model.task_queue.tasks.len(),
        read_model.journal_entries,
        read_model.checkpoint_entries
    );
    Ok(())
}

fn print_sessions() -> Result<()> {
    for session in &RuntimeHandle::open()?.inspect()?.sessions {
        println!(
            "{} mode={:?} turns={} task={:?}",
            session.id.0, session.mode, session.turn_count, session.active_task
        );
    }
    Ok(())
}

fn print_models() -> Result<()> {
    for model in &RuntimeHandle::open()?.inspect()?.models {
        println!(
            "{}:{} availability={:?}",
            model.key.provider, model.key.model, model.availability
        );
    }
    Ok(())
}

fn print_providers() -> Result<()> {
    println!("hosted providers disabled by local-first policy");
    Ok(())
}

fn print_skills() -> Result<()> {
    let read_model = RuntimeHandle::open()?.inspect()?;
    for skill in read_model.skills {
        println!(
            "{} enabled={} active={} trust={:?}",
            skill.identity, skill.enabled, skill.active, skill.trust
        );
    }
    Ok(())
}

fn print_mcp() -> Result<()> {
    let read_model = RuntimeHandle::open()?.inspect()?;
    println!(
        "MCP servers={} policy_enabled={} auto_connect=false",
        read_model.mcp_servers.len(),
        orbit_core::LocalFirstPolicy::mcp_enabled()
    );
    for server in read_model.mcp_servers {
        println!("{} state={:?}", server.config.id, server.state);
    }
    Ok(())
}

fn profile_path() -> Result<PathBuf> {
    let require_disposable = std::env::var("ORBIT_REQUIRE_DISPOSABLE_PROFILE")
        .map(|value| value == "1")
        .unwrap_or(false);
    if require_disposable && std::env::var("ORBIT_PROFILE_MODE").as_deref() != Ok("disposable") {
        bail!("verification requires ORBIT_PROFILE_MODE=disposable and an explicit ORBIT_PROFILE");
    }

    if let Some(path) = std::env::var_os("ORBIT_PROFILE") {
        let path = PathBuf::from(path);
        if !path.is_absolute() {
            bail!("ORBIT_PROFILE must be absolute");
        }
        if require_disposable {
            let default_profile = default_profile_path()?;
            if path
                .to_string_lossy()
                .eq_ignore_ascii_case(&default_profile.to_string_lossy())
            {
                bail!("verification profile must not be the normal Orbit profile");
            }
        }
        return Ok(path);
    }
    if require_disposable {
        bail!("verification requires an explicit absolute ORBIT_PROFILE");
    }
    default_profile_path()
}

fn default_profile_path() -> Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .context("Orbit profile root is unavailable; set absolute ORBIT_PROFILE")?;
    Ok(base.join("Orbit"))
}
