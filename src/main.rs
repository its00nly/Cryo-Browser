mod app;
mod blocklist;
mod chrome;
mod config;
mod homepage;
mod pages_blocked;
mod settings;

// (module declaration order kept stable so feature branches can append
// their own `mod` lines without conflicting with this list)

fn main() {
    app::run();
}
