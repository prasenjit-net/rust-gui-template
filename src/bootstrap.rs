//! Opens the window.
use crate::{APP_NAME, app::App, cli::WindowArgs, platform, storage::Storage, ui::theme};
use eframe::egui;

pub(crate) fn run(args: WindowArgs) -> eframe::Result<()> {
    #[cfg(target_os = "windows")]
    platform::release_own_console();
    #[allow(unused_mut, reason = "not changed on Linux")]
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1240.0, 800.0])
            .with_min_inner_size([680.0, 460.0])
            .with_app_id(env!("CARGO_PKG_NAME"))
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icons/app.png"))
                    .expect("the bundled icon must be a valid PNG"),
            ),
        ..Default::default()
    };
    // Some Vulkan drivers, such as Intel's for UHD Graphics 630, crash the
    // process, which leaves no error to recover from. WGPU_BACKEND overrides it.
    #[cfg(target_os = "windows")]
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup {
        use eframe::wgpu::Backends;
        setup.instance_descriptor.backends = (Backends::DX12 | Backends::GL).with_env();
    }
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::EventLoopBuilderExtMacOS;
        // The app draws its own title bar, with the system's buttons on top.
        options.viewport = options
            .viewport
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false);
        // The default menu's Quit ends the process without a chance to save.
        // The app handles the shortcut itself.
        options.event_loop_builder = Some(Box::new(|builder| {
            builder.with_default_menu(false);
        }));
    }
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| {
            platform::configure_fonts(&cc.egui_ctx);
            theme::configure(&cc.egui_ctx);
            let storage = Storage::for_user().filter(|_| !args.fresh);
            let mut app = App::restored(storage, args.file);
            if let Some(theme) = args.theme {
                app.settings.appearance.theme = theme;
            }
            Ok(Box::new(app))
        }),
    )
}
