//! Cryo Browser entry point.

mod app;
mod chrome;
mod homepage;
mod settings;

#[cfg(any(
    feature = "session-restore",
    feature = "bookmarks",
    feature = "history",
    feature = "privacy-mode"
))]
mod config;
#[cfg(feature = "bookmarks")]
mod bookmarks;
#[cfg(feature = "history")]
mod history;
#[cfg(feature = "privacy-mode")]
mod blocklist;
#[cfg(feature = "download-manager")]
mod downloads;
#[cfg(any(feature = "history", feature = "bookmarks", feature = "privacy-mode"))]
mod pages;

use app::{BrowserCommand, CryoApp};
use settings::Settings;
use tao::{
    dpi::LogicalSize,
    event::{ElementState, Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    keyboard::{Key, ModifiersState},
    window::WindowBuilder,
};

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<BrowserCommand>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let settings = Settings::load();
    #[cfg(feature = "session-restore")]
    let window_size = LogicalSize::new(settings.window_width, settings.window_height);
    #[cfg(not(feature = "session-restore"))]
    let window_size = LogicalSize::new(1000.0, 700.0);

    let window = WindowBuilder::new()
        .with_title("Cryo Browser")
        .with_inner_size(window_size)
        .with_min_inner_size(LogicalSize::new(640.0, 400.0))
        .build(&event_loop)
        .expect("failed to create window");

    let mut app = CryoApp::bootstrap(&window, proxy)?;
    let mut modifiers = ModifiersState::default();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                #[cfg(feature = "session-restore")]
                {
                    if !app.handle_command(BrowserCommand::SaveAndExit, &window) {
                        *control_flow = ControlFlow::Exit;
                    }
                }
                #[cfg(not(feature = "session-restore"))]
                {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(size),
                ..
            } => app.on_resize(size, window.scale_factor()),
            Event::WindowEvent {
                event: WindowEvent::ModifiersChanged(state),
                ..
            } => modifiers = state,
            Event::WindowEvent {
                event: WindowEvent::KeyboardInput { event: key_event, .. },
                ..
            } if key_event.state == ElementState::Pressed => {
                #[cfg(feature = "global-shortcuts")]
                dispatch_shortcut(&mut app, &window, &key_event.logical_key, modifiers, control_flow);
            }
            Event::UserEvent(cmd) => {
                if !app.handle_command(cmd, &window) {
                    *control_flow = ControlFlow::Exit;
                }
            }
            _ => {}
        }
    });
}

#[cfg(feature = "global-shortcuts")]
fn dispatch_shortcut(
    app: &mut CryoApp,
    window: &tao::window::Window,
    key: &Key,
    modifiers: ModifiersState,
    control_flow: &mut ControlFlow,
) {
    #[cfg(feature = "devtools")]
    if matches!(key, Key::F12) {
        let _ = app.handle_command(BrowserCommand::OpenDevTools, window);
        return;
    }

    if !modifiers.control_key() {
        return;
    }

    let handled = match key {
        Key::Character(c) if c.eq_ignore_ascii_case("t") && !modifiers.shift_key() => {
            app.handle_command(
                BrowserCommand::NewTab {
                    #[cfg(feature = "privacy-mode")]
                    private: false,
                },
                window,
            )
        }
        Key::Character(c) if c.eq_ignore_ascii_case("w") => app.handle_command(
            BrowserCommand::CloseTab { index: None },
            window,
        ),
        Key::Character(c) if c.eq_ignore_ascii_case("r") => {
            app.handle_command(BrowserCommand::Refresh, window)
        }
        Key::Character(c) if c.eq_ignore_ascii_case("l") => {
            app.handle_command(BrowserCommand::FocusAddress, window)
        }
        #[cfg(feature = "find-in-page")]
        Key::Character(c) if c.eq_ignore_ascii_case("f") => {
            app.handle_command(BrowserCommand::FindOpen, window)
        }
        #[cfg(feature = "bookmarks")]
        Key::Character(c) if c.eq_ignore_ascii_case("d") => {
            app.handle_command(BrowserCommand::ToggleBookmark, window)
        }
        #[cfg(feature = "history")]
        Key::Character(c) if c.eq_ignore_ascii_case("h") => app.handle_command(
            BrowserCommand::Navigate {
                url: "cryo://history".into(),
            },
            window,
        ),
        #[cfg(feature = "privacy-mode")]
        Key::Character(c) if c.eq_ignore_ascii_case("n") && modifiers.shift_key() => app
            .handle_command(
                BrowserCommand::NewTab { private: true },
                window,
            ),
        #[cfg(feature = "bookmarks")]
        Key::Character(c) if c.eq_ignore_ascii_case("o") && modifiers.shift_key() => app
            .handle_command(
                BrowserCommand::Navigate {
                    url: "cryo://bookmarks".into(),
                },
                window,
            ),
        #[cfg(feature = "devtools")]
        Key::Character(c) if c.eq_ignore_ascii_case("i") && modifiers.shift_key() => {
            app.handle_command(BrowserCommand::OpenDevTools, window)
        }
        Key::Character(c) if matches!(c.as_ref(), "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9") => {
            let idx = c.chars().next().unwrap() as usize - '1' as usize;
            app.handle_command(BrowserCommand::JumpTab { index: idx }, window)
        }
        Key::Tab => {
            if modifiers.shift_key() {
                app.handle_command(BrowserCommand::PrevTab, window)
            } else {
                app.handle_command(BrowserCommand::NextTab, window)
            }
        }
        _ => true,
    };

    if !handled {
        *control_flow = ControlFlow::Exit;
    }
}
