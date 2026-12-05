fn main() {
    if let Err(err) = qy_movie::server::run() {
        eprintln!("QY MOVIE server error: {err:#}");
        std::process::exit(1);
    }
}
