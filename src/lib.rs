#[cfg(target_os = "android")] mod platform;
mod game;
mod camera;
mod farm;
mod geo;
mod render;
#[cfg(target_os = "macos")]
pub fn run() -> anyhow::Result<()> {
    let events = winit::event_loop::EventLoop::new()?;
    start(events, std::path::PathBuf::new())
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    platform::init(app.clone());
    let dir = app.internal_data_path().expect("private storage");
    let events = winit::event_loop::EventLoop::builder()
        .with_android_app(app)
        .build()
        .expect("event loop");
    start(events, dir).expect("start");
}

fn start(_: winit::event_loop::EventLoop<()>, _: std::path::PathBuf) -> anyhow::Result<()> {
    Ok(())
}
