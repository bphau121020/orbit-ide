use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use orbit_agent::{
    AgentMode, AgentRuntimeWorker, RuntimeCommand, RuntimeCommandResult, RuntimeWorkerConfig,
};
use orbit_core::{APP_NAME, VERSION};
use orbit_store::OrbitStore;
use std::io::{self, BufRead, IsTerminal, Write};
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
    #[cfg(windows)]
    store: Arc<OrbitStore>,
}

impl RuntimeHandle {
    fn open() -> Result<Self> {
        let profile = profile_path()?;
        #[cfg(windows)]
        let profile = {
            let root = profile.to_str().context("Invalid profile path")?;
            paths::init_windows_profile(Some(root), release_channel::app_identifier())?;
            if profile.join("orbit.sqlite").try_exists()? {
                bail!(
                    "Legacy CLI database found. Keep it intact and reconcile it before using this profile with the IDE."
                );
            }
            paths::validate_custom_data_dir(paths::database_dir())?
        };
        std::fs::create_dir_all(&profile)
            .with_context(|| format!("cannot create Orbit profile {}", profile.display()))?;
        let store = Arc::new(OrbitStore::open(profile.join("orbit.sqlite"))?);
        let worker = AgentRuntimeWorker::start_default_with_store(
            store.clone(),
            RuntimeWorkerConfig::new(32, 128),
        )?;
        let skills_root = std::env::current_dir()?.join(".agents").join("skills");
        if skills_root.is_dir() {
            worker
                .cli_client()
                .configure_skill_roots(vec![skills_root])?;
        }
        Ok(Self {
            worker,
            #[cfg(windows)]
            store,
        })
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
        Some(Command::Skills) => print_skills(&RuntimeHandle::open()?),
        Some(Command::Mcp) => print_mcp(&RuntimeHandle::open()?),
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

#[derive(Default)]
struct CommandScope {
    audit: std::collections::VecDeque<String>,
}

impl CommandScope {
    fn record(&mut self, entry: String) {
        println!("{entry}");
        if self.audit.len() == 128 {
            self.audit.pop_front();
        }
        self.audit.push_back(entry);
    }

    fn execute(
        &mut self,
        handle: &RuntimeHandle,
        session: orbit_agent::AgentSessionId,
        command: &str,
        input: &mut dyn BufRead,
    ) -> Result<()> {
        use orbit_agent::{
            ActionId, ApprovalId, CommandSpec, ExecutionAttemptId, PermissionDecision, ToolKind,
            ToolOperation, ToolRequest, ToolValue, WorkspaceBoundary,
        };

        let mut words = command.split_whitespace().skip(1);
        let Some(flag @ ("--version" | "--help")) = words.next() else {
            bail!("Usage: /exec --version|--help [timeout-ms]");
        };
        let timeout_ms = words.next().unwrap_or("5000").parse::<u64>()?;
        if words.next().is_some() || !(1..=30_000).contains(&timeout_ms) {
            bail!("Expected one optional timeout in 1..=30000 ms");
        }
        let task_id = handle
            .inspect()?
            .sessions
            .into_iter()
            .find(|s| s.id == session && matches!(s.mode, AgentMode::Agent | AgentMode::Queue))
            .and_then(|s| s.active_task)
            .context("Submit a prompt in agent or queue mode first")?;
        let executable = std::env::current_exe()?.canonicalize()?;
        let boundary = WorkspaceBoundary::new(std::env::current_dir()?)?.with_executable_root(
            executable
                .parent()
                .context("Missing executable directory")?,
        )?;
        let workspace = boundary.root().display().to_string();
        let operation = ToolOperation::ExecuteCommand(CommandSpec {
            executable: executable.clone(),
            args: vec![flag.to_owned()],
            cwd: boundary.root().to_path_buf(),
            env: Default::default(),
            timeout_ms,
        });
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let id = format!("cli-{}-{stamp}", std::process::id());
        let request = ToolRequest::new(
            task_id,
            ExecutionAttemptId {
                task_id,
                sequence: 1,
            },
            ActionId::new(id.clone()).map_err(|_| anyhow::anyhow!("Invalid command identity"))?,
            workspace.clone(),
            ToolKind::Terminal,
            operation.target(),
        )?;
        let client = handle.worker.client();
        let now = || -> Result<u64> {
            Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as u64)
        };
        let label = format!("session={} task={task_id:?} action={id}", session.0);
        self.record(format!(
            "{label} command={executable:?} {flag} cwd={workspace:?} timeout_ms={timeout_ms}"
        ));
        let expires_at_ms = now()? + 30_000;
        print!("Type /approve within 30s or /deny (default): ");
        io::stdout().flush()?;
        let mut answer = String::new();
        input.read_line(&mut answer)?;
        let now_ms = now()?;
        if now_ms >= expires_at_ms || answer.trim() != "/approve" {
            let reason = if now_ms >= expires_at_ms {
                "expired"
            } else {
                "denied"
            };
            self.record(format!("{label} {reason}"));
            client.execute(RuntimeCommand::DenyAction { request, now_ms })?;
            return Ok(());
        }
        client.execute(RuntimeCommand::ConfigureToolWorkspace { boundary })?;
        let approval_id = ApprovalId::new(id)?;
        let decision = client.execute(RuntimeCommand::ApproveAction {
            request: request.clone(),
            approval_id: approval_id.clone(),
            expires_at_ms,
            now_ms: now()?,
        })?;
        self.record(format!("{label} {decision:?}"));
        if !matches!(
            decision,
            RuntimeCommandResult::PermissionChecked {
                decision: PermissionDecision::Allow,
                ..
            }
        ) {
            return Ok(());
        }
        let RuntimeCommandResult::ToolExecuted { result, .. } =
            client.execute(RuntimeCommand::ExecuteUserCommand {
                request,
                approval_id: Some(approval_id),
                operation,
                now_ms: now()?,
            })?
        else {
            bail!("Unexpected command result");
        };
        self.record(format!(
            "{label} outcome={:?} {:?}",
            result.outcome, result.message
        ));
        if let ToolValue::Command(output) = result.value {
            println!("{output:?}");
        }
        Ok(())
    }
}

fn chat_loop(
    mut input: impl BufRead,
    mut output: impl Write,
    interactive: bool,
    mut dispatch: impl FnMut(&str, &mut dyn BufRead) -> Result<()>,
) -> Result<()> {
    let mut line = String::new();
    loop {
        if interactive {
            write!(output, "orbit> ")?;
            output.flush()?;
        }
        line.clear();
        if input.read_line(&mut line)? == 0 {
            return Ok(());
        };
        match line.trim() {
            "/exit" => return Ok(()),
            "" => continue,
            command => {
                if let Err(error) = dispatch(command, &mut input) {
                    if !interactive {
                        return Err(error);
                    }
                    writeln!(output, "orbit: {error:#}")?;
                }
            }
        }
    }
}

fn run_chat() -> Result<()> {
    let handle = RuntimeHandle::open()?;
    let client = handle.worker.cli_client();
    let mut session = client.create_session(AgentMode::Ask)?;
    println!("Orbit chat; /help, /status, /skills, /mcp, /stop, /exit");
    let stdin = io::stdin();
    let stdout = io::stdout();
    let interactive = stdin.is_terminal() && stdout.is_terminal();
    let events = handle.worker.cli_client();
    let (stop, stopped) = std::sync::mpsc::channel::<()>();
    let listener = std::thread::spawn(move || -> Result<()> {
        let mut output = io::stdout();
        loop {
            let batch = events.events(std::time::Duration::from_millis(100))?;
            if batch.snapshot_required {
                writeln!(output, "Output interrupted. Use /history to refresh.")?;
            }
            for event in batch.events {
                match event {
                    orbit_agent::RuntimeEvent::StreamText { text, .. } => {
                        write!(
                            output,
                            "{}",
                            text.replace(
                                |c: char| c.is_control() && !matches!(c, '\n' | '\t'),
                                "�"
                            )
                        )?;
                        output.flush()?;
                    }
                    orbit_agent::RuntimeEvent::RequestLifecycle { lifecycle, .. }
                        if lifecycle.is_terminal() =>
                    {
                        writeln!(output, "\n{lifecycle:?}")?
                    }
                    orbit_agent::RuntimeEvent::TaskUpdated { task_id, state } => {
                        writeln!(output, "task={task_id:?} state={state:?}")?
                    }
                    _ => {}
                }
            }
            if stopped.try_recv() != Err(std::sync::mpsc::TryRecvError::Empty) {
                return Ok(());
            }
        }
    });
    let mut scope = CommandScope::default();
    let result = chat_loop(stdin.lock(), stdout, interactive, |command, input| {
        match command {
            "/audit" => {
                for entry in &scope.audit {
                    println!("{entry}");
                }
            }
            command if command == "/exec" || command.starts_with("/exec ") => {
                if !interactive {
                    bail!("Command execution requires an interactive terminal");
                }
                if let Err(error) = scope.execute(&handle, session, command, input) {
                    scope.record(format!("session={} /exec failed: {error:?}", session.0));
                    return Err(error);
                }
            }
            "/stop" => {
                let now_ms = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as u64;
                match client.cancel_session(session, now_ms) {
                    Ok(result) => println!("{result:?}"),
                    Err(error) => println!("Cancellation unavailable: {error}"),
                }
            }
            "/help" => println!(
                "/exec --version|--help [timeout-ms] /approve /deny /audit\n\
                 /help /new /sessions /select <session-id> /history [session-id] /model [index|clear] /send [turn-id] /mode /context /tasks /status /diff /skills /mcp /mcp-connect <id> /mcp-echo <id> <text> /stop /exit\n\
                 /send uses the last saved turn. Live dispatch requires an interactive terminal."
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
            "/skills" => print_skills(&handle)?,
            "/mcp" => print_mcp(&handle)?,
            command
                if matches!(
                    command.split_whitespace().next(),
                    Some("/mcp-connect" | "/mcp-echo")
                ) =>
            {
                if !interactive {
                    bail!("MCP actions require an interactive terminal");
                }
                local_mcp(&handle, command, input)?;
            }
            "/new" => {
                session = client.create_session(AgentMode::Ask)?;
                println!("session={}", session.0);
            }
            "/sessions" => {
                for entry in handle.inspect()?.sessions {
                    println!(
                        "session={} mode={:?} turns={}",
                        entry.id.0, entry.mode, entry.turn_count
                    );
                }
            }
            command if command.starts_with("/select ") => {
                let id = command[8..].trim().parse::<u64>()?;
                let entry = handle
                    .inspect()?
                    .sessions
                    .into_iter()
                    .find(|s| s.id.0 == id)
                    .context("Unknown session")?;
                handle
                    .worker
                    .client()
                    .execute(RuntimeCommand::SelectSession {
                        session_id: entry.id,
                    })?;
                session = entry.id;
                println!("session={} mode={:?}", session.0, entry.mode);
            }
            "/model" => {
                let snapshot = handle.inspect()?;
                let selected = snapshot
                    .sessions
                    .iter()
                    .find(|s| s.id == session)
                    .and_then(|s| s.preferred_model.as_ref());
                println!("selected={selected:?} registered={}", snapshot.models.len());
                for (i, model) in snapshot.models.iter().enumerate() {
                    println!("{} {:?}", i + 1, model.key);
                }
            }
            command if command.starts_with("/model ") => {
                let model = match command[7..].trim() {
                    "clear" => None,
                    value => {
                        let index = value
                            .parse::<usize>()?
                            .checked_sub(1)
                            .context("Index starts at 1")?;
                        Some(
                            handle
                                .inspect()?
                                .models
                                .get(index)
                                .context("Unknown model")?
                                .key
                                .clone(),
                        )
                    }
                };
                handle
                    .worker
                    .client()
                    .execute(RuntimeCommand::PreferModel {
                        session_id: session,
                        model,
                    })?;
                println!("Model preference saved");
            }
            command if command == "/send" || command.starts_with("/send ") => {
                let snapshot = client.inspect()?;
                let entry = snapshot
                    .sessions
                    .into_iter()
                    .find(|s| s.id == session)
                    .context("Unknown session")?;
                if !matches!(entry.mode, AgentMode::Agent | AgentMode::Queue) {
                    let reason =
                        "Dispatch requires /mode agent or /mode queue before submitting the prompt";
                    if interactive {
                        eprintln!("{reason}");
                        return Ok(());
                    }
                    bail!("{reason}");
                }
                let turn = match command.strip_prefix("/send ") {
                    Some(value) => {
                        let id = value.trim().parse::<u64>()?;
                        entry.turns.iter().find(|turn| turn.id.0 == id)
                    }
                    None => entry.turns.last(),
                }
                .context("No matching saved turn")?;
                let model = entry
                    .preferred_model
                    .context("Select a registered model first")?;
                let record = snapshot
                    .models
                    .iter()
                    .find(|record| record.key == model)
                    .context("Selected model is no longer eligible for dispatch")?;
                if !interactive && record.metadata_provenance != "offline-fixture" {
                    bail!("Live dispatch requires an interactive terminal");
                }
                let now_ms = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as u64;
                let result = client
                    .command(RuntimeCommand::DispatchTurn {
                        session_id: session,
                        turn_id: turn.id,
                        model,
                        now_ms,
                    })?
                    .wait()?;
                match result {
                    RuntimeCommandResult::TaskStarted { .. } => {
                        println!("Dispatch submitted for turn={}", turn.id.0);
                    }
                    RuntimeCommandResult::TaskWaiting { .. } => println!("Waiting for quota"),
                    _ => bail!("Unexpected dispatch result"),
                }
            }
            "/tasks" => println!("{:?}", handle.inspect()?.task_queue),
            "/diff" => {
                for change in handle.inspect()?.changes {
                    if change.session_id == session.0 {
                        println!(
                            "change={} path={:?} kind={:?} state={:?}",
                            change.id, change.path, change.kind, change.disposition
                        );
                    }
                }
            }
            command
                if command == "/history"
                    || command.starts_with("/history ")
                    || command == "/context" =>
            {
                let requested = command
                    .strip_prefix("/history ")
                    .map_or(Some(session.0), |raw| raw.trim().parse().ok());
                if let Some(entry) = handle
                    .inspect()?
                    .sessions
                    .into_iter()
                    .find(|entry| Some(entry.id.0) == requested)
                {
                    println!("session={}", entry.id.0);
                    if command == "/context" {
                        for (_, path) in entry.files {
                            println!("file={path:?}");
                        }
                    } else {
                        for turn in entry.turns {
                            for event in turn.activity {
                                println!("turn={} {event}", turn.id.0);
                            }
                            println!(
                                "turn={} prompt={:?} response={:?}",
                                turn.id.0, turn.prompt, turn.response
                            );
                        }
                    }
                } else {
                    println!("Unknown session");
                }
            }
            command if command == "/approve" || command == "/deny" || command == "/undo" => {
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
                        return Ok(());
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
            }
            _ => {}
        }
        Ok(())
    });
    drop(stop);
    listener
        .join()
        .map_err(|_| anyhow::anyhow!("Runtime listener stopped unexpectedly"))??;
    result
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
    let handle = RuntimeHandle::open()?;
    let snapshot = handle.inspect()?;
    #[cfg(windows)]
    {
        let next = handle
            .store
            .requests()?
            .into_iter()
            .map(|r| r.request_id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .context("Request identity exhausted")?;
        println!("next_request_id={next}");
    }
    for name in ["groq", "openrouter"] {
        let state = snapshot
            .models
            .iter()
            .find(|m| m.key.provider.as_str() == name)
            .map_or("disabled", |m| {
                if m.metadata_provenance == "offline-fixture" {
                    "offline-fixture"
                } else {
                    "configured, dispatch requires revalidation"
                }
            });
        println!("{name}: {state}");
        #[cfg(windows)]
        if let Some(target) =
            orbit_agent::providers::credential_reference(handle.store.path(), name)
        {
            println!("  credential_reference={target}");
        }
    }
    Ok(())
}

fn print_skills(handle: &RuntimeHandle) -> Result<()> {
    let read_model = handle.inspect()?;
    for skill in read_model.skills {
        println!(
            "{} enabled={} active={} trust={:?}",
            skill.identity, skill.enabled, skill.active, skill.trust
        );
    }
    Ok(())
}

fn local_mcp(handle: &RuntimeHandle, command: &str, input: &mut dyn BufRead) -> Result<()> {
    use orbit_agent::skills_mcp::{McpServerConfig, McpServerState, McpTransport, SkillTrust};

    let (verb, args) = command
        .split_once(char::is_whitespace)
        .unwrap_or((command, ""));
    let args = args.trim();
    let (id, text) = args.split_once(char::is_whitespace).unwrap_or((args, ""));
    let text = text.trim_start();
    let echo = verb == "/mcp-echo";
    if id.is_empty()
        || id.contains(':')
        || id.chars().any(char::is_control)
        || echo == text.is_empty()
    {
        bail!("Usage: /mcp-connect <id> or /mcp-echo <id> <text>");
    }
    let server = handle
        .inspect()?
        .mcp_servers
        .into_iter()
        .find(|s| s.config.id == id);
    if server.as_ref().is_some_and(|s| {
        !s.config.enabled || !matches!(s.config.transport, McpTransport::IsolatedLocal)
    }) {
        bail!("Only enabled IsolatedLocal servers are allowed");
    }
    if echo
        && !server
            .as_ref()
            .is_some_and(|s| s.state == McpServerState::Ready)
    {
        bail!("Connect the local server with /mcp-connect first");
    }
    print!("IsolatedLocal {command:?}. Type /approve within 30s or /deny (default): ");
    io::stdout().flush()?;
    let started = std::time::Instant::now();
    let mut answer = String::new();
    input.read_line(&mut answer)?;
    if answer.trim() != "/approve" || started.elapsed().as_secs() >= 30 {
        bail!("MCP action denied or expired");
    }

    let client = handle.worker.client();
    let id = id.to_owned();
    if echo {
        let result = client.execute(RuntimeCommand::CallLocalMcp {
            id,
            text: text.to_owned(),
            explicit_approval: true,
            cancelled: false,
            now_ms: SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as u64,
        })?;
        let RuntimeCommandResult::LocalMcpFinished { action_id, outcome } = result else {
            bail!("Unexpected MCP echo response");
        };
        println!("action={action_id:?} outcome={outcome:?}");
        return Ok(());
    }

    if server.is_none() {
        let config = McpServerConfig {
            id: id.clone(),
            transport: McpTransport::IsolatedLocal,
            enabled: true,
            trust: SkillTrust::UntrustedFilesystem,
        };
        if !matches!(
            client.execute(RuntimeCommand::RegisterMcpServer { config })?,
            RuntimeCommandResult::McpServerRegistered
        ) {
            bail!("Unexpected MCP registration response");
        }
    }
    match client.execute(RuntimeCommand::ConnectMcpServer {
        id: id.clone(),
        explicit_approval: true,
    })? {
        RuntimeCommandResult::McpConnectionState {
            id: connected,
            state,
        } if connected == id => {
            println!("server={id:?} state={state:?}");
        }
        _ => bail!("Unexpected MCP connection response"),
    }
    Ok(())
}

fn print_mcp(handle: &RuntimeHandle) -> Result<()> {
    let read_model = handle.inspect()?;
    println!(
        "MCP servers={} external_enabled={} isolated_local=approval_required auto_connect=false",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interactive_chat_recovers_and_stops_at_exit() -> Result<()> {
        let mut output = Vec::new();
        let mut seen = Vec::new();
        let input = b"bad\r\n  \n/skill Local:MySkill\n/exit\nignored\n";
        chat_loop(&input[..], &mut output, true, |command, _| {
            seen.push(command.to_owned());
            if command == "bad" {
                bail!("rejected");
            }
            Ok(())
        })?;
        assert_eq!(seen, ["bad", "/skill Local:MySkill"]);
        assert_eq!(output, b"orbit> orbit: rejected\norbit> orbit> orbit> ");
        Ok(())
    }

    #[test]
    fn piped_chat_accepts_final_line_without_prompt() -> Result<()> {
        let mut output = Vec::new();
        let mut seen = Vec::new();
        chat_loop(&b"hello"[..], &mut output, false, |command, _| {
            seen.push(command.to_owned());
            Ok(())
        })?;
        assert_eq!(seen, ["hello"]);
        assert!(output.is_empty());
        Ok(())
    }

    #[test]
    fn piped_chat_propagates_first_failure() {
        let result = chat_loop(&b"bad\nignored"[..], io::sink(), false, |command, _| {
            assert_eq!(command, "bad");
            bail!("rejected")
        });
        assert_eq!(result.unwrap_err().to_string(), "rejected");
    }
}
