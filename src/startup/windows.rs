use gpui::{App, Global, Task, WindowHandle};

use super::{Request, activation};
use crate::{app, workspace::Workspace};

#[derive(Default)]
struct Recent(Vec<WindowHandle<Workspace>>);
impl Global for Recent {}

pub(crate) fn track(handle: WindowHandle<Workspace>, cx: &mut App) -> anyhow::Result<()> {
    if !cx.has_global::<Recent>() {
        cx.set_global(Recent::default());
    }
    remember(handle, cx);
    handle.update(cx, |_, window, cx| {
        cx.observe_window_activation(window, move |_, window, cx| {
            if window.is_window_active() {
                remember(handle, cx);
            }
        })
        .detach();
    })?;
    Ok(())
}

fn remember(handle: WindowHandle<Workspace>, cx: &mut App) {
    let existing = cx.windows();
    let recent = cx.global_mut::<Recent>();
    recent
        .0
        .retain(|other| *other != handle && existing.contains(&(*other).into()));
    recent.0.push(handle);
}

pub(super) fn open(request: Request, cx: &mut App) -> anyhow::Result<Task<anyhow::Result<()>>> {
    let launch = request.launch(cx)?;
    let program = request.program(&crate::settings::SettingsStore::get(cx).shell);
    let existing = cx.windows();
    let target = (!request.new_window)
        .then(|| {
            cx.try_global::<Recent>().and_then(|recent| {
                recent
                    .0
                    .iter()
                    .rev()
                    .find(|handle| existing.contains(&(**handle).into()))
                    .copied()
            })
        })
        .flatten();
    if let Some(window) = target {
        window.update(cx, |this, window, cx| {
            this.start_session(launch, program, window, cx)
        })??;
        log::info!("startup: reused terminal window");
        activate(window, request, cx)?;
        return Ok(Task::ready(Ok(())));
    }
    let opening = app::open(launch, program, cx)?;
    Ok(cx.spawn(async move |cx| {
        let window = opening.await?;
        cx.update(|cx| {
            app::in_cells(window, cx)?;
            log::info!("startup: created terminal window");
            activate(window, request, cx)
        })
    }))
}

fn activate(window: WindowHandle<Workspace>, request: Request, cx: &mut App) -> anyhow::Result<()> {
    let Request {
        title,
        activation_token,
        ..
    } = request;
    window.update(cx, |workspace, window, cx| {
        if let Some(title) = title {
            workspace.name_shown(title, window, cx);
        }
        cx.activate(true);
        if let Err(error) = activation::activate(window, activation_token.as_deref()) {
            log::warn!("startup: activation failed: {error:#}");
            window.activate_window();
        }
    })
}
