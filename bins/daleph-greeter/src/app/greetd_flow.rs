use super::auth::{format_greetd_error, AuthEvent, GreetdHandle};
use daleph_greeter_core::{
    build_session_env, shell_split_exec, AuthMessageType, GreetdClient, Response, SecretString,
    SessionEntry,
};
use futures::channel::mpsc::UnboundedSender;
use std::collections::HashMap;
use std::time::Duration;

enum StepNext {
    Prompt(AuthEvent),
    Reply(Response),
}

enum FlowStep {
    Done(AuthEvent),
    Continue(Response),
}

struct FlowContext<'a> {
    client: &'a mut GreetdClient,
    tx: &'a UnboundedSender<AuthEvent>,
    username: &'a str,
    session: &'a SessionEntry,
    extra: &'a HashMap<String, String>,
    pending_input: Option<SecretString>,
    pam_note: Option<String>,
}

pub(super) async fn run_preview_flow(
    username: String,
    password: SecretString,
    session_name: String,
    tx: UnboundedSender<AuthEvent>,
) {
    if password.is_empty() {
        let _ = tx.unbounded_send(AuthEvent::Info("Place your finger on the reader...".into()));
        tokio::time::sleep(Duration::from_millis(1200)).await;
        let ev = if username == "badfinger" {
            AuthEvent::Failed("Fingerprint not recognized".into())
        } else {
            AuthEvent::Started {
                session_name,
                username,
            }
        };
        let _ = tx.unbounded_send(ev);
        return;
    }
    let ev = if password.as_str() == "bad" {
        AuthEvent::Failed("Preview auth failure (hint: any password except \"bad\")".into())
    } else {
        AuthEvent::Started {
            session_name,
            username,
        }
    };
    let _ = tx.unbounded_send(ev);
}

pub(super) async fn run_greetd_flow(
    handle: GreetdHandle,
    responding: bool,
    username: String,
    password: SecretString,
    session: SessionEntry,
    extra: HashMap<String, String>,
    tx: UnboundedSender<AuthEvent>,
) {
    let mut guard = handle.lock().await;
    if guard.is_none() {
        match GreetdClient::connect().await {
            Ok(c) => *guard = Some(c),
            Err(err) => {
                let _ = tx.unbounded_send(AuthEvent::Failed(err));
                return;
            }
        }
    }
    let Some(client) = guard.as_mut() else {
        let _ = tx.unbounded_send(AuthEvent::Failed("Missing greetd connection".into()));
        return;
    };
    let ev = drive_steps(
        client, &tx, responding, username, password, &session, &extra,
    )
    .await;
    if !matches!(ev, AuthEvent::Prompt { .. }) {
        if matches!(ev, AuthEvent::Failed(_)) {
            let _ = client.cancel_session().await;
        }
        *guard = None;
    }
    let _ = tx.unbounded_send(ev);
}

async fn drive_steps(
    client: &mut GreetdClient,
    tx: &UnboundedSender<AuthEvent>,
    responding: bool,
    username: String,
    password: SecretString,
    session: &SessionEntry,
    extra: &HashMap<String, String>,
) -> AuthEvent {
    let pending_input = if password.is_empty() {
        None
    } else {
        Some(password)
    };
    let mut ctx = FlowContext {
        client,
        tx,
        username: &username,
        session,
        extra,
        pending_input,
        pam_note: None,
    };
    let mut resp =
        match initial_reply(ctx.client, responding, ctx.username, &mut ctx.pending_input).await {
            Ok(r) => r,
            Err(err) => return AuthEvent::Failed(err),
        };
    for _ in 0..12 {
        match step_once(&mut ctx, resp).await {
            Ok(FlowStep::Done(ev)) => return ev,
            Ok(FlowStep::Continue(next)) => resp = next,
            Err(err) => return AuthEvent::Failed(err),
        }
    }
    AuthEvent::Failed("Too many authentication prompts".into())
}

async fn step_once(ctx: &mut FlowContext<'_>, resp: Response) -> Result<FlowStep, String> {
    match resp {
        Response::Success => {
            let ev =
                launch_greetd_session(ctx.client, ctx.username.to_string(), ctx.session, ctx.extra)
                    .await?;
            Ok(FlowStep::Done(ev))
        }
        Response::Error {
            error_type,
            description,
        } => Err(format_greetd_error(
            error_type,
            &description,
            ctx.pam_note.as_deref(),
        )),
        Response::AuthMessage {
            auth_message_type,
            auth_message,
        } => step_auth_msg(ctx, auth_message_type, auth_message).await,
    }
}

async fn step_auth_msg(
    ctx: &mut FlowContext<'_>,
    msg_type: AuthMessageType,
    msg: String,
) -> Result<FlowStep, String> {
    match handle_auth_msg(ctx, msg_type, msg).await? {
        StepNext::Prompt(ev) => Ok(FlowStep::Done(ev)),
        StepNext::Reply(next) => Ok(FlowStep::Continue(next)),
    }
}

async fn initial_reply(
    client: &mut GreetdClient,
    responding: bool,
    username: &str,
    pending_input: &mut Option<SecretString>,
) -> Result<Response, String> {
    if responding {
        client
            .post_auth_secret(Some(pending_input.take().unwrap_or_default()))
            .await
    } else {
        client.create_session(username.to_string()).await
    }
}

async fn handle_auth_msg(
    ctx: &mut FlowContext<'_>,
    kind: AuthMessageType,
    msg: String,
) -> Result<StepNext, String> {
    match kind {
        AuthMessageType::Secret | AuthMessageType::Visible => {
            if let Some(secret) = ctx.pending_input.take().filter(|s| !s.is_empty()) {
                return Ok(StepNext::Reply(
                    ctx.client.post_auth_secret(Some(secret)).await?,
                ));
            }
            Ok(StepNext::Prompt(AuthEvent::Prompt {
                message: msg,
                secret: kind == AuthMessageType::Secret,
            }))
        }
        AuthMessageType::Info | AuthMessageType::Error => {
            emit_pam_status(ctx, kind, msg);
            Ok(StepNext::Reply(ctx.client.post_auth_response(None).await?))
        }
    }
}

fn emit_pam_status(ctx: &mut FlowContext<'_>, kind: AuthMessageType, msg: String) {
    let text = msg.trim().to_string();
    if text.is_empty() {
        return;
    }
    let ev = if kind == AuthMessageType::Error {
        ctx.pam_note = Some(text.clone());
        AuthEvent::Error(text)
    } else {
        AuthEvent::Info(text)
    };
    let _ = ctx.tx.unbounded_send(ev);
}

async fn launch_greetd_session(
    client: &mut GreetdClient,
    username: String,
    session: &SessionEntry,
    extra: &HashMap<String, String>,
) -> Result<AuthEvent, String> {
    let cmd = shell_split_exec(&session.exec);
    if cmd.is_empty() {
        return Err(format!("Invalid Exec command for {}", session.name));
    }
    let env = build_session_env(session, extra);
    match client.start_session(cmd, env).await? {
        Response::Success => Ok(AuthEvent::Started {
            session_name: session.name.clone(),
            username,
        }),
        Response::Error { description, .. } => {
            Err(format!("Failed starting session: {description}"))
        }
        Response::AuthMessage { auth_message, .. } => Err(auth_message),
    }
}
