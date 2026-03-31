#![allow(dead_code, unused_imports)]
use crate::app::state::AppState;
use crate::chat::consensus::ConsensusSnapshot;
use crate::chat::model::{Message, MessageStatus};
use crate::llm::client::LlmClient;
use crate::llm::prompts::{build_planning_prompt, build_turn_prompt, PromptMode};
use crate::llm::retry::{user_facing_error_message, RetryPolicy};
use crate::persona::schema::AvatarProfile;
use crate::repo::grounding::extract_grounding_refs;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use tracing::warn;

/// Events emitted by the orchestrator to the TUI event loop.
#[derive(Debug, Clone)]
pub enum OrchestratorEvent {
    /// A persona is about to start generating.
    PersonaThinking { persona_name: String },
    /// A persona has finished — message is ready.
    MessageReady { message: Message },
    /// The cost counter was updated.
    CostUpdated,
    /// A non-fatal LLM error occurred (surfaced to user).
    LlmErrorSurfaced {
        persona_name: String,
        error_msg: String,
    },
    /// Orchestrator is idle and ready for next operator input.
    Idle,
    /// A consensus snapshot has been produced.
    ConsensusReady { snapshot: ConsensusSnapshot },
}

/// Central orchestrator for sequential multi-agent discussion.
/// All state mutations are serialised through a Mutex<AppState>.
pub struct Orchestrator {
    state: Arc<Mutex<AppState>>,
    client: Arc<LlmClient>,
    retry_policy: RetryPolicy,
    event_tx: mpsc::UnboundedSender<OrchestratorEvent>,
}

impl Orchestrator {
    pub fn new(
        state: Arc<Mutex<AppState>>,
        client: Arc<LlmClient>,
        max_retries: u32,
        event_tx: mpsc::UnboundedSender<OrchestratorEvent>,
    ) -> Self {
        Self {
            state,
            client,
            retry_policy: RetryPolicy::new(max_retries),
            event_tx,
        }
    }

    /// Run a full discussion round: each persona responds in order to the operator's question.
    pub async fn run_discussion_round(&self, operator_message: &str, mode: PromptMode) {
        // Record operator message
        {
            let mut state = self.state.lock().await;
            let msg = Message::new_operator(&state.session_id.to_string(), operator_message);
            state.push_message(msg);
        }

        // Collect personas to iterate (avoid holding lock across await)
        let personas: Vec<AvatarProfile> = {
            let state = self.state.lock().await;
            state.personas.clone()
        };

        for persona in &personas {
            self.run_persona_turn(persona, mode.clone()).await;
        }

        let _ = self.event_tx.send(OrchestratorEvent::Idle);
    }

    /// Run a single persona's turn within the discussion.
    async fn run_persona_turn(&self, persona: &AvatarProfile, mode: PromptMode) {
        let persona_name = persona.name.clone();

        // Notify TUI that this persona is thinking
        let _ = self.event_tx.send(OrchestratorEvent::PersonaThinking {
            persona_name: persona_name.clone(),
        });

        // Snapshot state needed for prompt (avoid holding lock across await)
        let (session_id, workspace, recent_msgs, system_prompt) = {
            let state = self.state.lock().await;
            let ws = state
                .workspace
                .clone()
                .expect("workspace must be loaded before discussion");
            let msgs: Vec<Message> = state.messages_slice().into_iter().cloned().collect();
            let repo_summary = ws.summary();
            let sys_prompt = persona.build_system_prompt(&repo_summary);
            (state.session_id.to_string(), ws, msgs, sys_prompt)
        };

        let msg_refs: Vec<&Message> = recent_msgs.iter().collect();

        // Build the turn-specific prompt (used as the final user message to the LLM)
        let turn_prompt = match mode {
            PromptMode::Planning => build_planning_prompt(persona, &msg_refs, &workspace, None),
            _ => build_turn_prompt(persona, &msg_refs, &workspace, mode, None),
        };

        // Make LLM call with retry — system prompt is persona identity, turn prompt is the task
        let client = self.client.clone();
        let sys = system_prompt.clone();
        let turn = turn_prompt.clone();

        let result = self
            .retry_policy
            .execute(&persona_name, || {
                let client = client.clone();
                let sys = sys.clone();
                let turn = turn.clone();
                async move { client.complete(&sys, &[("user", &turn)]).await }
            })
            .await;

        match result {
            Ok(response) => {
                let grounding = extract_grounding_refs(&response.content, &workspace);

                // Collect reference IDs from recent messages
                let reference_ids: Vec<_> =
                    recent_msgs.iter().take(3).map(|m| m.id.clone()).collect();

                let mut msg = Message::new_persona(
                    &session_id,
                    &persona_name,
                    &response.content,
                    reference_ids,
                    grounding,
                );
                msg.status = MessageStatus::Persisted;
                let msg_id = msg.id.clone();

                {
                    let mut state = self.state.lock().await;
                    state.cost.record(&session_id, &msg_id.0, &response.usage);
                    state.push_message(msg.clone());
                }

                let _ = self
                    .event_tx
                    .send(OrchestratorEvent::MessageReady { message: msg });
                let _ = self.event_tx.send(OrchestratorEvent::CostUpdated);
            }
            Err(e) => {
                let error_msg = user_facing_error_message(&e, &persona_name);
                warn!(persona = %persona_name, error = %e, "LLM call failed after retries");

                // Record error as a system message so the conversation state is preserved
                let err_msg = Message::new_system(&session_id, &error_msg);
                {
                    let mut state = self.state.lock().await;
                    state.push_message(err_msg.clone());
                }

                let _ = self.event_tx.send(OrchestratorEvent::LlmErrorSurfaced {
                    persona_name,
                    error_msg,
                });
            }
        }
    }

    /// FR-009: Operator-triggered consensus summary.
    /// Collects recent messages and asks the LLM to produce a structured summary.
    pub async fn generate_consensus_summary(&self) {
        let _ = self.event_tx.send(OrchestratorEvent::PersonaThinking {
            persona_name: "System".into(),
        });

        let (session_id, recent_msgs, first_persona_prompt) = {
            let state = self.state.lock().await;
            let ws = state.workspace.clone().expect("workspace must be loaded");
            let msgs: Vec<Message> = state.recent_messages(30).into_iter().cloned().collect();
            // Use the first persona's profile for the summary request
            let persona = state.personas.first().cloned();
            let prompt_ctx = persona
                .map(|p| p.build_system_prompt(&ws.summary()))
                .unwrap_or_else(|| "You are a neutral summariser.".into());
            (state.session_id.to_string(), msgs, prompt_ctx)
        };

        let msg_refs: Vec<&Message> = recent_msgs.iter().collect();
        let summary_prompt = ConsensusSnapshot::build_summary_prompt(&msg_refs);

        let client = self.client.clone();
        let sys = first_persona_prompt.clone();

        let result = self
            .retry_policy
            .execute("consensus_summary", || {
                let client = client.clone();
                let sys = sys.clone();
                let prompt = summary_prompt.clone();
                async move { client.complete(&sys, &[("user", &prompt)]).await }
            })
            .await;

        match result {
            Ok(response) => {
                let mut snapshot = ConsensusSnapshot::new(&session_id);
                snapshot.summary = response.content.clone();

                // Record as a system message
                let sys_msg = Message::new_system(
                    &session_id,
                    format!("## Consensus Summary\n{}", response.content),
                );
                {
                    let mut state = self.state.lock().await;
                    state
                        .cost
                        .record(&session_id, &sys_msg.id.0, &response.usage);
                    state.push_message(sys_msg.clone());
                }

                let _ = self
                    .event_tx
                    .send(OrchestratorEvent::MessageReady { message: sys_msg });
                let _ = self.event_tx.send(OrchestratorEvent::CostUpdated);
                let _ = self
                    .event_tx
                    .send(OrchestratorEvent::ConsensusReady { snapshot });
            }
            Err(e) => {
                let error_msg = user_facing_error_message(&e, "Consensus");
                let err_msg = Message::new_system(&session_id, &error_msg);
                {
                    let mut state = self.state.lock().await;
                    state.push_message(err_msg.clone());
                }
                let _ = self.event_tx.send(OrchestratorEvent::LlmErrorSurfaced {
                    persona_name: "Consensus".into(),
                    error_msg,
                });
            }
        }

        let _ = self.event_tx.send(OrchestratorEvent::Idle);
    }

    /// Generate a single system-authored planning response.
    pub async fn generate_system_plan(&self, topic: Option<String>) {
        let topic_prompt = topic
            .map(|t| format!(" for: {}", t))
            .unwrap_or_else(|| " for the current discussion context".to_string());
        let prompt = format!(
            "Provide a structured delivery plan{}.

Include:
1. Sequencing/phases
2. Dependencies
3. Estimate range (optimistic / realistic / pessimistic)
4. Assumptions and unknowns
5. Proactive risks grounded in the repository and current conversation context.",
            topic_prompt
        );
        self.generate_system_response("Plan", prompt).await;
    }

    /// Generate a single system-authored risk analysis response.
    pub async fn generate_system_risks(&self, topic: Option<String>) {
        let topic_prompt = topic
            .map(|t| format!(" for: {}", t))
            .unwrap_or_else(|| " for the current discussion context".to_string());
        let prompt = format!(
            "Identify and rank the key risks and constraints{}.

For each risk include:
- title
- impact
- likelihood
- mitigation
- repository evidence or explicit uncertainty when evidence is missing.",
            topic_prompt
        );
        self.generate_system_response("Risk Analysis", prompt).await;
    }

    async fn generate_system_response(&self, title: &str, prompt: String) {
        let _ = self.event_tx.send(OrchestratorEvent::PersonaThinking {
            persona_name: "System".into(),
        });

        let (session_id, recent_msgs, system_prompt) = {
            let state = self.state.lock().await;
            let ws = state.workspace.clone().expect("workspace must be loaded");
            let msgs: Vec<Message> = state.recent_messages(30).into_iter().cloned().collect();
            let repo_summary = ws.summary();
            let sys = format!(
                "You are the system synthesizer for the TechFlow Dev Team Simulator.\n\nRepository context:\n{}\n\nYour job is to produce one consolidated, concise, grounded response based on the current discussion history and repository context. Do not roleplay as a persona. Cite files/components where relevant and state uncertainty explicitly when evidence is incomplete.",
                repo_summary
            );
            (state.session_id.to_string(), msgs, sys)
        };

        let history = recent_msgs
            .iter()
            .map(|m| format!("[{}]: {}", m.author_id, m.content))
            .collect::<Vec<_>>()
            .join("\n\n");
        let full_prompt = format!("## Current Discussion\n{}\n\n## Task\n{}", history, prompt);

        let client = self.client.clone();
        let sys = system_prompt.clone();
        let result = self
            .retry_policy
            .execute(title, || {
                let client = client.clone();
                let sys = sys.clone();
                let full_prompt = full_prompt.clone();
                async move { client.complete(&sys, &[("user", &full_prompt)]).await }
            })
            .await;

        match result {
            Ok(response) => {
                let sys_msg =
                    Message::new_system(&session_id, format!("## {}\n{}", title, response.content));
                {
                    let mut state = self.state.lock().await;
                    state
                        .cost
                        .record(&session_id, &sys_msg.id.0, &response.usage);
                    state.push_message(sys_msg.clone());
                }
                let _ = self
                    .event_tx
                    .send(OrchestratorEvent::MessageReady { message: sys_msg });
                let _ = self.event_tx.send(OrchestratorEvent::CostUpdated);
            }
            Err(e) => {
                let error_msg = user_facing_error_message(&e, title);
                let err_msg = Message::new_system(&session_id, &error_msg);
                {
                    let mut state = self.state.lock().await;
                    state.push_message(err_msg.clone());
                }
                let _ = self.event_tx.send(OrchestratorEvent::LlmErrorSurfaced {
                    persona_name: title.into(),
                    error_msg,
                });
            }
        }

        let _ = self.event_tx.send(OrchestratorEvent::Idle);
    }
}
