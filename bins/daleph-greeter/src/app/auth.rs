use super::greetd_flow::run_greetd_flow;
use super::messages::Message;
use super::state::GreeterApp;
use daleph_greeter_core::{exit_compositor, GreetdClient, SecretString, SessionEntry};
use iced::widget::text_input;
use iced::Task;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

pub type GreetdHandle = Arc<Mutex<Option<GreetdClient>>>;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AuthStage {
    #[default]
    Idle,
    Authenticating,
    Prompting {
        message: String,
        secret: bool,
    },
    Starting,
}

impl AuthStage {
    pub fn is_busy(&self) -> bool {
        matches!(self, Self::Authenticating | Self::Starting)
    }
}

#[derive(Debug, Clone)]
pub enum AuthResult {
    Prompt {
        message: String,
        secret: bool,
    },
    Started {
        session_name: String,
        username: String,
    },
}

impl GreeterApp {
    pub(super) fn handle_submit(&mut self) -> Task<Message> {
        if self.auth_stage.is_busy() {
            return Task::none();
        }
        if self.is_locked_out() {
            let msg = format!("Too many failed attempts, wait {}s", self.lockout_remaining);
            return self.fail_inline(&msg, false);
        }
        let username = self.username_input.trim().to_string();
        if username.is_empty() {
            return self.fail_inline("Enter a username", true);
        }
        let Some(session) = self.sessions.get(self.session_idx).cloned() else {
            return self.fail_inline("No session available in /usr/share/wayland-sessions", false);
        };
        let password = self.password_input.take();
        if self.preview_mode {
            return self.run_preview_submit(username, password, session.name);
        }
        self.spawn_greetd_submit(username, password, session)
    }

    fn fail_inline(&mut self, msg: &str, focus_user: bool) -> Task<Message> {
        self.banner = Some(msg.to_string());
        self.banner_is_error = true;
        let id = if focus_user {
            self.ids.user.clone()
        } else {
            self.ids.password.clone()
        };
        text_input::focus(id)
    }

    fn run_preview_submit(
        &mut self,
        username: String,
        password: SecretString,
        session_name: String,
    ) -> Task<Message> {
        self.auth_stage = AuthStage::Authenticating;
        self.banner = None;
        self.banner_is_error = false;
        Task::perform(
            async move {
                if password.as_str() == "bad" {
                    Err("Preview auth failure (hint: any password except \"bad\")".to_string())
                } else {
                    Ok(AuthResult::Started {
                        session_name,
                        username,
                    })
                }
            },
            Message::AuthOutcome,
        )
    }

    fn spawn_greetd_submit(
        &mut self,
        username: String,
        password: SecretString,
        session: SessionEntry,
    ) -> Task<Message> {
        let responding = matches!(self.auth_stage, AuthStage::Prompting { .. });
        self.auth_stage = AuthStage::Authenticating;
        self.banner = None;
        self.banner_is_error = false;
        let client = self.client.clone();
        let extra = self.config.extra_env.clone();
        Task::perform(
            async move { run_greetd_flow(client, responding, username, password, session, extra).await },
            Message::AuthOutcome,
        )
    }

    pub(super) fn handle_auth_outcome(
        &mut self,
        outcome: Result<AuthResult, String>,
    ) -> Task<Message> {
        self.password_input.clear();
        match outcome {
            Ok(AuthResult::Prompt { message, secret }) => {
                self.auth_stage = AuthStage::Prompting { message, secret };
                self.banner = None;
                self.banner_is_error = false;
                text_input::focus(self.ids.password.clone())
            }
            Ok(AuthResult::Started {
                session_name,
                username,
            }) => self.finish_started(username, session_name),
            Err(err) => self.record_auth_failure(err),
        }
    }

    fn record_auth_failure(&mut self, err: String) -> Task<Message> {
        self.auth_stage = AuthStage::Idle;
        self.failed_attempts = self.failed_attempts.saturating_add(1);
        let delay = cooldown_secs_for_failures(self.failed_attempts);
        let msg = format_failure_banner(&err, self.failed_attempts, delay);
        if delay > 0 {
            self.lockout_until = Some(Instant::now() + Duration::from_secs(delay));
            self.lockout_remaining = delay;
        }
        self.banner = Some(msg);
        self.banner_is_error = true;
        text_input::focus(self.ids.password.clone())
    }

    fn finish_started(&mut self, username: String, session_name: String) -> Task<Message> {
        self.reset_auth_failures();
        self.saved_state.record_login(&username, &session_name);
        self.saved_state.save(&self.state_path);
        if self.preview_mode {
            self.auth_stage = AuthStage::Idle;
            self.banner = Some(format!(
                "Preview ready: would start {session_name} as {username}"
            ));
            self.banner_is_error = false;
            return Task::none();
        }
        self.auth_stage = AuthStage::Starting;
        exit_compositor();
        std::process::exit(0);
    }
}

pub(super) fn cooldown_secs_for_failures(attempts: u32) -> u64 {
    match attempts {
        0..=2 => 0,
        3 => 3,
        4 => 5,
        _ => 10,
    }
}

fn format_failure_banner(err: &str, attempts: u32, delay: u64) -> String {
    if delay > 0 {
        format!("{err} ({attempts} failed attempts, wait {delay}s)")
    } else if attempts >= 2 {
        format!("{err} ({attempts} failed attempts)")
    } else {
        err.to_string()
    }
}
