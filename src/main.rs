mod app;
mod camera;
mod control;
mod gpu;
mod math;
mod prelude;
mod renderer;
mod shape;


fn main() {
    env_logger::init();

    if let Err(e) = app::run() {
        eprintln!("Cantucci error: {e:?}");
        std::process::exit(1);
    }
}
