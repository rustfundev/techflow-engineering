mod app;
mod chat;
mod llm;
mod persona;
mod repo;
mod tui;

use std::sync::Arc;

use anyhow::Context;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use tokio::sync::{mpsc, Mutex};
use tracing::info;
use tracing_subscriber::EnvFilter;

use app::state::{ScrollState, TurnState};
use app::{config::Config, state::AppState};
use chat::orchestrator::{Orchestrator, OrchestratorEvent};
use llm::client::LlmClient;
use persona::loader::load_personas;
use repo::scanner::scan_repository;
use tui::{
    input::{apply_scroll, handle_key_event, InputAction},
    render::{render_frame, total_rendered_message_lines, visible_message_rows, InputState},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialise tracing
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .init();

    let config = Config::parse_args();

    // ── Startup validation ───────────────────────────────────────────────────
    eprintln!("[startup] Loading personas from '{}'…", config.personas_dir);
    let personas = load_personas(&config.personas_dir).context("Failed to load persona files")?;
    eprintln!("[startup] {} personas loaded ✓", personas.len());

    eprintln!("[startup] Scanning repository '{}'…", config.repo);
    let workspace = scan_repository(&config.repo).context("Failed to scan repository")?;
    eprintln!(
        "[startup] Repository indexed — {} source files ✓",
        workspace.source_files.len()
    );

    // ── Build shared state ───────────────────────────────────────────────────
    let mut initial_state = AppState::new();
    initial_state.personas = personas;
    initial_state.workspace = Some(workspace);

    // T023 — roster validation gate (blocks session start if invalid)
    initial_state
        .activate()
        .map_err(|e| anyhow::anyhow!("Session startup failed: {}", e))?;

    let state = Arc::new(Mutex::new(initial_state));

    // ── LLM client ───────────────────────────────────────────────────────────
    let client = Arc::new(
        LlmClient::new(&config.api_key, &config.model, config.llm_timeout_secs)
            .context("Failed to initialise LLM client")?,
    );

    // ── Event channel ────────────────────────────────────────────────────────
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<OrchestratorEvent>();

    let orchestrator = Arc::new(Orchestrator::new(
        state.clone(),
        client,
        config.max_retries,
        event_tx,
    ));

    // ── Set up TUI ───────────────────────────────────────────────────────────
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut input_state = InputState::default();
    // Track last-known terminal height for scroll offset calculations (T075)
    let mut pane_height: u16 = 24;

    info!("TechFlow simulator started");

    loop {
        // ── Draw frame ───────────────────────────────────────────────────────
        {
            let state_guard = state.lock().await;
            terminal.draw(|f| {
                // Capture the effective pane height for scroll calculations.
                // The message pane is roughly the terminal height minus header(3) and input(3).
                let h = f.area().height.saturating_sub(6);
                pane_height = h.max(1);
                render_frame(f, &state_guard, &input_state);
            })?;
        }

        // ── Process orchestrator events (non-blocking) ───────────────────────
        while let Ok(evt) = event_rx.try_recv() {
            match evt {
                OrchestratorEvent::PersonaThinking { persona_name } => {
                    let mut s = state.lock().await;
                    s.turn_state = TurnState::Generating { persona_name };
                }
                OrchestratorEvent::MessageReady { .. } => {
                    // T075: auto-scroll to bottom when not pinned
                    let mut s = state.lock().await;
                    let messages = s.messages_slice();
                    let total = total_rendered_message_lines(&messages);
                    let visible = visible_message_rows(pane_height);
                    s.scroll.on_new_message(total, visible);
                }
                OrchestratorEvent::CostUpdated
                | OrchestratorEvent::ConsensusReady { .. }
                | OrchestratorEvent::LlmErrorSurfaced { .. } => {
                    // State already updated — redraw on next loop
                }
                OrchestratorEvent::Idle => {
                    let mut s = state.lock().await;
                    s.turn_state = TurnState::Idle;
                }
            }
        }

        // ── Process keyboard input ───────────────────────────────────────────
        if event::poll(std::time::Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                match handle_key_event(key, &mut input_state) {
                    InputAction::Quit => break,
                    InputAction::Scroll(action) => {
                        // T075/T076: apply scroll action to shared state
                        let mut s = state.lock().await;
                        let messages = s.messages_slice();
                        let total = total_rendered_message_lines(&messages);
                        let visible = visible_message_rows(pane_height);
                        let max_offset = ScrollState::max_offset(total, visible);
                        apply_scroll(&action, &mut s.scroll, max_offset);
                    }
                    InputAction::RequestSummary => {
                        let should_start = {
                            let mut s = state.lock().await;
                            s.try_begin_action("Generating summary...")
                        };
                        if should_start {
                            let orch = orchestrator.clone();
                            tokio::spawn(async move {
                                orch.generate_consensus_summary().await;
                            });
                        }
                    }
                    InputAction::RequestPlan { topic } => {
                        let should_start = {
                            let mut s = state.lock().await;
                            s.try_begin_action("Generating plan...")
                        };
                        if should_start {
                            let orch = orchestrator.clone();
                            tokio::spawn(async move {
                                orch.generate_system_plan(topic).await;
                            });
                        }
                    }
                    InputAction::RequestRisks { topic } => {
                        let should_start = {
                            let mut s = state.lock().await;
                            s.try_begin_action("Generating risk analysis...")
                        };
                        if should_start {
                            let orch = orchestrator.clone();
                            tokio::spawn(async move {
                                orch.generate_system_risks(topic).await;
                            });
                        }
                    }
                    InputAction::Submit { text, mode } => {
                        let should_start = {
                            let mut s = state.lock().await;
                            s.try_begin_action("Starting discussion...")
                        };
                        if should_start {
                            let orch = orchestrator.clone();
                            tokio::spawn(async move {
                                orch.run_discussion_round(&text, mode).await;
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    // ── Cleanup ──────────────────────────────────────────────────────────────
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    info!("TechFlow simulator exited cleanly");
    Ok(())
}
