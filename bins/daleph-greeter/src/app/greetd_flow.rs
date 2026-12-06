use super::auth::{AuthResult, GreetdHandle};
use daleph_greeter_core::{
    build_session_env, shell_split_exec, AuthMessageType, ErrorType, GreetdClient, Response,
    SecretString, SessionEntry,
};
use std::collections::HashMap;

enum StepNext {
    Prompt(AuthResult),
    Reply(Response),
}

pub(super) async fn run_greetd_flow(
    handle: GreetdHandle,
    responding: bool,
    username: String,
    password: SecretString,
    session: SessionEntry,
    extra: HashMap<String, String>,
) -> Result<AuthResult, String> {
    let mut guard = handle.lock().await;
    if guard.is_none() {
        *guard = Some(GreetdClient::connect().await?);
    }
    let Some(client) = guard.as_mut() else {
        return Err("Missing greetd connection".into());
    };
    let res = drive_steps(client, responding, username, password, &session, &extra).await;
    if !matches!(res, Ok(AuthResult::Prompt { .. })) {
        if res.is_err() {
            let _ = client.cancel_session().await;
        }
        *guard = None;
    }
    res
}

enum FlowStep {
    Done(AuthResult),
    Continue(Response),
}

struct FlowContext<'a> {
    client: &'a mut GreetdClient,
    username: &'a str,
    session: &'a SessionEntry,
    extra: &'a HashMap<String, String>,
    pending_input: Option<SecretString>,
    pam_note: Option<String>,
}

async fn drive_steps(
    client: &mut GreetdClient,
    responding: bool,
    username: String,
    password: SecretString,
    session: &SessionEntry,
    extra: &HashMap<String, String>,
) -> Result<AuthResult, String> {
    let mut ctx = FlowContext {
        client,
        username: &username,
        session,
        extra,
        pending_input: Some(password),
        pam_note: None,
    };
    let mut resp =
        initial_reply(ctx.client, responding, ctx.username, &mut ctx.pending_input).await?;
    for _ in 0..8 {
        match step_once(&mut ctx, resp).await? {
            FlowStep::Done(res) => return Ok(res),
            FlowStep::Continue(next) => resp = next,
        }
    }
    Err("Too many authentication prompts".into())
}

async fn step_once(ctx: &mut FlowContext<'_>, resp: Response) -> Result<FlowStep, String> {
    match resp {
        Response::Success => {
            let res =
                launch_greetd_session(ctx.client, ctx.username.to_string(), ctx.session, ctx.extra)
                    .await?;
            Ok(FlowStep::Done(res))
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
    match handle_auth_msg(
        ctx.client,
        msg_type,
        msg,
        &mut ctx.pending_input,
        &mut ctx.pam_note,
    )
    .await?
    {
        StepNext::Prompt(prompt) => Ok(FlowStep::Done(prompt)),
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
        client.post_auth_secret(pending_input.take()).await
    } else {
        client.create_session(username.to_string()).await
    }
}

async fn handle_auth_msg(
    client: &mut GreetdClient,
    kind: AuthMessageType,
    msg: String,
    pending_input: &mut Option<SecretString>,
    pam_note: &mut Option<String>,
) -> Result<StepNext, String> {
    match kind {
        AuthMessageType::Secret | AuthMessageType::Visible => {
            if let Some(secret) = pending_input.take() {
                Ok(StepNext::Reply(
                    client.post_auth_secret(Some(secret)).await?,
                ))
            } else {
                Ok(StepNext::Prompt(AuthResult::Prompt {
                    message: msg,
                    secret: kind == AuthMessageType::Secret,
                }))
            }
        }
        AuthMessageType::Info | AuthMessageType::Error => {
            if kind == AuthMessageType::Error && !msg.trim().is_empty() {
                *pam_note = Some(msg);
            }
            Ok(StepNext::Reply(client.post_auth_response(None).await?))
        }
    }
}

async fn launch_greetd_session(
    client: &mut GreetdClient,
    username: String,
    session: &SessionEntry,
    extra: &HashMap<String, String>,
) -> Result<AuthResult, String> {
    let cmd = shell_split_exec(&session.exec);
    if cmd.is_empty() {
        return Err(format!("Invalid Exec command for {}", session.name));
    }
    let env = build_session_env(session, extra);
    match client.start_session(cmd, env).await? {
        Response::Success => Ok(AuthResult::Started {
            session_name: session.name.clone(),
            username,
        }),
        Response::Error { description, .. } => {
            Err(format!("Failed starting session: {description}"))
        }
        Response::AuthMessage { auth_message, .. } => Err(auth_message),
    }
}

fn format_greetd_error(kind: ErrorType, desc: &str, pam_note: Option<&str>) -> String {
    if let Some(note) = pam_note {
        return note.to_string();
    }
    match kind {
        ErrorType::AuthError => "Authentication failed. Please try again.".into(),
        ErrorType::Error => {
            if desc.trim().is_empty() {
                "Login service returned an error".into()
            } else {
                desc.to_string()
            }
        }
    }
}
