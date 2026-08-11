mod app;
mod chrome;
mod config;
mod history;
mod homepage;
mod pages_history;
mod settings;

// (module declaration order kept stable so feature branches can append
// their own `mod` lines without conflicting with this list)

fn main() {
    app::run();
}
