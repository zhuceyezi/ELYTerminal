#[cfg(target_os = "linux")]
fn main() {
    use ely_gpui_component::Assets;
    use elyterminal::{
        app,
        settings::{SettingsStore, StartIn},
        term::shell::{ShellIntegration, launch},
        workspace::{CloseSession, NewSession, SelectSession},
    };
    use gpui::{Action, Focusable};
    use std::time::Duration;

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("elyterminal=info"))
        .init();
    gpui_platform::linux(gpui::WindowingModes::WAYLAND | gpui::WindowingModes::X11)
        .with_assets(Assets)
        .run(|cx| {
            ely_gpui_component::init(cx).unwrap();
            let ready = app::start(cx).unwrap();
            let launch = launch(
                &SettingsStore::get(cx).shell,
                &[],
                std::env::temp_dir(),
                &cx.global::<ShellIntegration>().0,
            )
            .unwrap();
            let handle = app::open(launch, elyterminal::sessions::Program::default(), cx).unwrap();
            cx.spawn(async move |cx| {
            let handle = handle.await.unwrap();
            ready.send();
                cx.background_executor()
                    .timer(Duration::from_millis(300))
                    .await;
                for (action, count, focused) in [
                    (Box::new(NewSession) as Box<dyn Action>, 2, 1),
                    (Box::new(SelectSession(0)), 2, 0),
                    (Box::new(CloseSession), 1, 0),
                ] {
                    handle
                        .update(cx, |_, window, cx| window.dispatch_action(action, cx))
                        .unwrap();
                    cx.background_executor()
                        .timer(Duration::from_millis(100))
                        .await;
                    handle
                        .update(cx, |workspace, window, cx| {
                            assert_eq!(workspace.sessions().len(), count);
                            let session = &workspace.sessions()[focused];
                            assert!(session.terminal().focus_handle(cx).is_focused(window));
                        })
                        .unwrap();
                }
                cx.update(|cx| {
                    SettingsStore::update(cx, |settings| settings.start_in = StartIn::Session)
                }).unwrap();
                handle
                    .update(cx, |_, window, cx| {
                        window.dispatch_action(Box::new(NewSession), cx)
                    })
                    .unwrap();
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                handle
                    .update(cx, |workspace, _, _| {
                        assert_eq!(workspace.sessions().len(), 2);
                        assert_eq!(
                            workspace.sessions()[1].pane().folder,
                            workspace.sessions()[0].pane().folder
                        );
                    })
                    .unwrap();
                let original = handle.update(cx, |workspace, window, cx| {
                    let source = &workspace.sessions()[0];
                    let (id, shell, folder) = (source.id, source.pane().program.shell.clone(), source.pane().folder.clone());
                    workspace.duplicate(id, window, cx);
                    let copy = &workspace.sessions()[1];
                    assert_ne!(copy.id, id);
                    assert_eq!(copy.pane().program.shell, shell);
                    assert_eq!(copy.pane().folder, folder);
                    assert!(copy.terminal().focus_handle(cx).is_focused(window));
                    workspace.reorder(0, 2, cx);
                    assert_eq!(workspace.sessions()[2].id, id);
                    (id, workspace.sessions()[0].id)
                }).unwrap();
                handle.update(cx, |workspace, window, cx| {
                    assert!(workspace.sessions()[0].terminal().focus_handle(cx).is_focused(window));
                    assert_eq!(workspace.sessions()[2].id, original.0);
                    assert_eq!(workspace.sessions()[0].id, original.1);
                    workspace.reorder(2, 0, cx);
                    assert!(workspace.sessions()[1].terminal().focus_handle(cx).is_focused(window));
                }).unwrap();
                println!(
                    "SESSION ACTION REGRESSION PASSED: new, select, close, focus, Start in Session, duplicate shell/folder, reorder identity/focus"
                );
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
}

#[cfg(not(target_os = "linux"))]
fn main() {}
