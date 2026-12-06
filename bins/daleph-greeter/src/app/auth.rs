use super::greetd_flow::{run_greetd_flow, run_preview_flow};
use super::messages::Message;
use super::state::GreeterApp;
use daleph_greeter_core::{exit_compositor, ErrorType, GreetdClient, SecretString, SessionEntry};
use futures::channel::mpsc::unbounded;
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
pub enum AuthEvent {
    Info(String),
    Error(String),
    Prompt {
        message: String,
        secret: bool,
    },
    Started {
        session_name: String,
        username: String,
    },
    Failed(String),
}

impl GreeterApp {
    pub(super) fn handle_submit(&mut self) -> Task<Message> {
        let Some((username, session)) = self.validate_auth_ready() else {
            return text_input::focus(self.ids.password.clone());
        };
        let password = self.password_input.take();
        self.launch_auth_stream(username, password, session)
    }

    pub(super) fn start_fingerprint_auth(&mut self) -> Task<Message> {
        if !self.fingerprint_enabled {
            return Task::none();
        }
        let Some((username, session)) = self.validate_auth_ready() else {
            return text_input::focus(self.ids.password.clone());
        };
        self.password_input.clear();
        self.launch_auth_stream(username, SecretString::default(), session)
    }

    fn validate_auth_ready(&mut self) -> Option<(String, SessionEntry)> {
        if self.auth_stage.is_busy() {
            return None;
        }
        if self.is_locked_out() {
            let msg = format!("Too many failed attempts, wait {}s", self.lockout_remaining);
            self.set_error_banner(msg);
            return None;
        }
        let username = self.username_input.trim().to_string();
        if username.is_empty() {
            self.set_error_banner("Enter a username".into());
            return None;
        }
        let Some(session) = self.sessions.get(self.session_idx).cloned() else {
            self.set_error_banner("No session available in /usr/share/wayland-sessions".into());
            return None;
        };
        Some((username, session))
    }

    fn set_error_banner(&mut self, msg: String) {
        self.banner = Some(msg);
        self.banner_is_error = true;
    }

    fn launch_auth_stream(
        &mut self,
        username: String,
        password: SecretString,
        session: SessionEntry,
    ) -> Task<Message> {
        let responding = matches!(self.auth_stage, AuthStage::Prompting { .. });
        self.abort_pending_auth();
        self.auth_stage = AuthStage::Authenticating;
        self.banner = None;
        self.banner_is_error = false;
        let gen = self.auth_gen;
        let (tx, rx) = unbounded();
        if self.preview_mode {
            tokio::spawn(run_preview_flow(username, password, session.name, tx));
        } else {
            let (client, extra) = (self.client.clone(), self.config.extra_env.clone());
            tokio::spawn(run_greetd_flow(
                client, responding, username, password, session, extra, tx,
            ));
        }
        let (task, handle) = Task::stream(rx)
            .map(move |ev| Message::AuthEvent(gen, ev))
            .abortable();
        self.auth_abort = Some(handle);
        task
    }

    pub(super) fn abort_pending_auth(&mut self) {
        self.auth_gen = self.auth_gen.wrapping_add(1);
        if let Some(handle) = self.auth_abort.take() {
            handle.abort();
        }
    }

    pub(super) fn cancel_auth(&mut self) -> Task<Message> {
        self.abort_pending_auth();
        self.auth_stage = AuthStage::Idle;
        self.password_input.clear();
        self.banner = None;
        self.banner_is_error = false;
        let client = self.client.clone();
        Task::perform(
            async move {
                let mut guard = client.lock().await;
                if let Some(mut c) = guard.take() {
                    let _ = c.cancel_session().await;
                }
            },
            |()| Message::Noop,
        )
    }

    pub(super) fn handle_auth_event(&mut self, gen: u64, ev: AuthEvent) -> Task<Message> {
        if gen != self.auth_gen {
            return Task::none();
        }
        match ev {
            AuthEvent::Info(msg) => self.on_auth_info(msg, false),
            AuthEvent::Error(msg) => self.on_auth_info(msg, true),
            AuthEvent::Prompt { message, secret } => {
                self.auth_abort = None;
                self.auth_stage = AuthStage::Prompting { message, secret };
                text_input::focus(self.ids.password.clone())
            }
            AuthEvent::Started {
                session_name,
                username,
            } => self.finish_started(username, session_name),
            AuthEvent::Failed(err) => self.record_auth_failure(err),
        }
    }

    fn on_auth_info(&mut self, msg: String, is_error: bool) -> Task<Message> {
        self.banner = Some(msg);
        self.banner_is_error = is_error;
        Task::none()
    }

    fn record_auth_failure(&mut self, err: String) -> Task<Message> {
        self.auth_abort = None;
        self.password_input.clear();
        self.auth_stage = AuthStage::Idle;
        self.failed_attempts = self.failed_attempts.saturating_add(1);
        let delay = cooldown_secs_for_failures(self.failed_attempts);
        if delay > 0 {
            self.lockout_until = Some(Instant::now() + Duration::from_secs(delay));
            self.lockout_remaining = delay;
        }
        self.banner = Some(format_failure_banner(&err, self.failed_attempts, delay));
        self.banner_is_error = true;
        text_input::focus(self.ids.password.clone())
    }

    fn finish_started(&mut self, username: String, session_name: String) -> Task<Message> {
        self.auth_abort = None;
        self.password_input.clear();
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

pub(super) fn format_greetd_error(kind: ErrorType, desc: &str, pam_note: Option<&str>) -> String {
    if let Some(note) = pam_note {
        return note.to_string();
    }
    match kind {
        ErrorType::AuthError => "Authentication failed. Please try again.".into(),
        ErrorType::Error if desc.trim().is_empty() => "Login service returned an error".into(),
        ErrorType::Error => desc.to_string(),
    }
}
