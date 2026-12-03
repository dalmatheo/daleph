use super::greetd_flow::run_greetd_flow;
use super::messages::Message;
use super::state::GreeterApp;
use daleph_greeter_core::{exit_compositor, GreetdClient, GreeterState, SessionEntry};
use iced::widget::text_input;
use iced::Task;
use std::sync::Arc;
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
        let username = self.username_input.trim().to_string();
        if username.is_empty() {
            return self.fail_inline("Enter a username", true);
        }
        let Some(session) = self.sessions.get(self.session_idx).cloned() else {
            return self.fail_inline("No session available in /usr/share/wayland-sessions", false);
        };
        let password = self.password_input.clone();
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
        password: String,
        session_name: String,
    ) -> Task<Message> {
        self.auth_stage = AuthStage::Authenticating;
        self.banner = None;
        Task::perform(
            async move {
                if password == "bad" {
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
        password: String,
        session: SessionEntry,
    ) -> Task<Message> {
        let responding = matches!(self.auth_stage, AuthStage::Prompting { .. });
        self.auth_stage = AuthStage::Authenticating;
        self.banner = None;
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
                text_input::focus(self.ids.password.clone())
            }
            Ok(AuthResult::Started {
                session_name,
                username,
            }) => self.finish_started(username, session_name),
            Err(err) => {
                self.auth_stage = AuthStage::Idle;
                self.banner = Some(err);
                self.banner_is_error = true;
                text_input::focus(self.ids.password.clone())
            }
        }
    }

    fn finish_started(&mut self, username: String, session_name: String) -> Task<Message> {
        let state = GreeterState {
            last_user: Some(username.clone()),
            last_session: Some(session_name.clone()),
        };
        state.save(&self.state_path);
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
