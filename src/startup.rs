mod activation;
mod ipc;
mod request;
mod restore;
mod windows;

use anyhow::Context as _;
use ely_gpui_component::Assets;
use gpui::App;

use crate::app;
use ipc::Instance;
pub use request::Request;
pub(crate) use windows::track;

/// Starts a graphical owner, or sends this invocation to the existing owner.
pub fn run() -> anyhow::Result<()> {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    if arguments.len() == 1 && arguments[0] == "--help" {
        println!(
            "ELYTerminal\n\nUsage: elyterminal [--new-window] [FOLDER | --working-directory DIR] [-T TITLE] [--noclose] [-e COMMAND [ARGS...]]\n\nLinux reuses the most recently active terminal window by default.\nDirectory aliases: --workdir, --directory, --startingDirectory, -d. A single command string runs through /bin/sh -c."
        );
        return Ok(());
    }
    if arguments.len() == 1 && arguments[0] == "--version" {
        println!(
            "ELYTerminal {} (Linux window reuse, detachable sessions)",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }
    let keeps = arguments.iter().all(|arg| arg == "--new-window");
    let request = Request::parse(arguments, std::env::current_dir()?)?;
    let Instance::Owner(owner) = ipc::claim(&request)? else {
        return Ok(());
    };
    let requests = owner.listen()?;
    gpui_platform::linux(gpui::WindowingModes::WAYLAND | gpui::WindowingModes::X11)
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            let started = (|| {
                ely_gpui_component::init(cx).context("startup: Ely initialization failed")?;
                let ready = app::start(cx)?;
                let open = match restore::open(keeps, cx)? {
                    Some(restored) => restored,
                    None => windows::open(request, cx)?,
                };
                app::after_start(requests, "startup", cx, async move |incoming, cx| {
                    let result = match cx.update(|cx| windows::open(incoming.request, cx)) {
                        Ok(opening) => opening.await,
                        Err(error) => Err(error),
                    }
                    .map_err(|error| format!("startup: {error:#}"));
                    if let Err(error) = &result {
                        log::error!("{error}");
                    }
                    let _ = incoming.reply.send(result);
                });
                anyhow::Ok((ready, open))
            })();
            let (ready, open) = match started {
                Ok(started) => started,
                Err(error) => return refuse(error, cx),
            };
            cx.spawn(async move |cx| match open.await {
                Ok(()) => ready.send(),
                Err(error) => cx.update(|cx| refuse(error, cx)),
            })
            .detach();
        });
    drop(owner);
    Ok(())
}

fn refuse(error: anyhow::Error, cx: &mut App) {
    let shown = app::refused(&error, cx);
    cx.spawn(async move |_| {
        if let Err(shown) = shown.await {
            log::error!("startup: {shown:#}");
            std::process::exit(1);
        }
    })
    .detach();
}
