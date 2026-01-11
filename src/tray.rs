use std::io::Cursor;

use color_eyre::Result;
use image::ImageReader;
use tracing::{debug, error, info};
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};
use winit::{
    application::ApplicationHandler,
    event::{StartCause, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::WindowId,
};

#[derive(Debug)]
enum UserEvent {
    TrayIconEvent(TrayIconEvent),
    MenuEvent(MenuEvent),
}

struct App {
    tray_icon: Option<TrayIcon>,
}

impl App {
    fn new() -> Self {
        Self { tray_icon: None }
    }

    fn new_tray_icon() -> Result<TrayIcon> {
        let (icon_rgba, icon_width, icon_height) = {
            let icon_bytes = include_bytes!("icon.png");

            let image = ImageReader::new(Cursor::new(icon_bytes))
                .with_guessed_format()?
                .decode()?
                .into_rgba8();

            let (width, height) = image.dimensions();
            (image.into_raw(), width, height)
        };
        let icon = Icon::from_rgba(icon_rgba, icon_width, icon_height)?;

        Ok(TrayIconBuilder::new()
            .with_menu(Box::new(Self::new_tray_menu()))
            .with_tooltip("winit - awesome windowing lib")
            .with_icon(icon)
            .with_icon_as_template(true)
            .with_title("x")
            .build()?)
    }

    fn new_tray_menu() -> Menu {
        let menu = Menu::new();
        let item1 = MenuItem::new("item1", true, None);
        if let Err(err) = menu.append(&item1) {
            println!("{err:?}");
        }
        menu
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
        debug!("App resumed");
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        debug!(event=?event, window_id=?window_id, "Window event");
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, cause: StartCause) {
        if StartCause::Init == cause {
            #[cfg(not(target_os = "linux"))]
            {
                self.tray_icon = Some(Self::new_tray_icon());
            }

            #[cfg(target_os = "macos")]
            unsafe {
                use objc2_core_foundation::{CFRunLoopGetMain, CFRunLoopWakeUp};

                let rl = CFRunLoopGetMain().unwrap();
                CFRunLoopWakeUp(&rl);
            }
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: UserEvent) {
        debug!(event=?event, "User event");
    }
}

pub fn init_tray() -> Result<()> {
    let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;

    event_loop.set_control_flow(ControlFlow::Wait);

    let proxy = event_loop.create_proxy();
    TrayIconEvent::set_event_handler(Some(move |event| {
        if let Err(e) = proxy.send_event(UserEvent::TrayIconEvent(event)) {
            error!(error=?e, "Failed to send tray icon event");
        }
    }));

    let proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(move |event| {
        if let Err(e) = proxy.send_event(UserEvent::MenuEvent(event)) {
            error!(error=?e, "Failed to send menu event");
        }
    }));

    let mut app = App::new();

    let menu_channel = MenuEvent::receiver();
    let tray_channel = TrayIconEvent::receiver();

    #[cfg(target_os = "linux")]
    std::thread::spawn(|| {
        gtk::init().unwrap();

        let _tray_icon = App::new_tray_icon();

        gtk::main();
    });

    info!("Starting tray event loop");
    event_loop.run_app(&mut app)?;

    Ok(())
}
