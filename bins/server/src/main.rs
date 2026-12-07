fn get_bind_addr_args(mut args: std::env::Args) -> Option<(String, u16)> {
    let addr = args.nth(1)?;
    let port = args.next()?.parse::<u16>().ok()?;

    Some((addr, port))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let Some(bind_addr) = get_bind_addr_args(std::env::args()) else {
        eprintln!(
            "Missing bind address.\n\
            Usage: server <ADDRESS> <PORT>\n\
            Example: server 127.0.0.1 25252"
        );
        return Ok(());
    };

    app::App::new()
        .setup_log(log::LevelFilter::Info)
        .run(bind_addr)
        .await
}
