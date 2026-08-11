mod app;
mod chrome;
mod config;
mod homepage;
mod settings;
mod shortcuts;

// (module declaration order kept stable so feature branches can append
// their own `mod` lines without conflicting with this list)

fn main() {
    app::run();
}
