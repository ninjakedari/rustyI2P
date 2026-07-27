use std::{ io::{self, Write}, net::TcpStream, thread, time::Duration};

use clap::Parser;
use colored::Colorize;
use futures_util::TryStreamExt;
use reqwest::Client;
use warp::{Filter, reply::html};
use emissary_cli::cli::{Arguments, HttpProxyOptions, MetricsOptions, PortForwardingOptions, ReseedOptions, RouterUiOptions, SocksProxyOptions, TransitOptions, TunnelOptions};

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long, default_value = "http://i2p-projekt.i2p")]
    target: String,

    #[arg(short, long, default_value_t = 8790)]
    port: u16,

    #[arg(long, default_value_t = 4444)]
    upstream: u16,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    print_banner();

    println!(
        "{} {} => {}",
        "[CONFIG]".bold().red(),
        "Target".purple(),
        args.target.bright_cyan()
    );
    println!(
        "{} {} => 127.0.0.1:{}",
        "[CONFIG]".bold().red(),
        "Local Api".purple(),
        args.port.to_string().bright_cyan()
    );

    launch_embedded_router(args.upstream);

    if !wait_for_upstream(args.upstream) {
        println!(
            "\n{}",
            "[FATAL] Could not connect to I2P Router."
                .bright_red()
                .bold()
        );
        return;
    }

    let proxy_url = format!("http://127.0.0.1:{}", args.upstream);
    let client = Client::builder()
        .proxy(reqwest::Proxy::http(&proxy_url).expect("Invalid proxy url"))
        .build()
        .expect("Failed to build HTTP client");

    let proxy_route = warp::path::full()
        .and(warp::method())
        .and(warp::header::headers_cloned())
        .and(warp::body::stream())
        .and_then(move |path: warp::path::FullPath, method, headers, body| {
            let client = client.clone();
            let target = args.target.clone();
            async move { handle_request(client, target, path, method, headers, body).await }
        });

        println!("\n{} Bridge is active. Access your API at:", "[SUCCESS]".green().bold());
        println!("  {}", format!("http://127.0.0.1:{}", args.port).underline().magenta());
        println!("{}", "Press CTRL+C to stop.".dimmed());

        warp::serve(proxy_route).run(([127, 0, 0, 1], args.port)).await;
}

fn print_banner() {
    let art = r#"
    ______
    .-"      "-.
   /            \
  |              |
  |,  .-.  .-.  ,|
  | )(_ /  \_ )( |
  |/     /\     \|
  (_     ^^     _)
   \__|IIIIII|__/
    | \IIIIII/ |
    \          /
     `--------`
    "#; 
    println!("{}", art.bright_green().bold());
    println!("I2P to API bridge");
    println!("------------------------\n");
}

fn launch_embedded_router(port: u16) {
    println!("{} Starting embedded I2P Router...", "[INIT]".bold().white());
    io::stdout().flush().unwrap();

    let emissary_args = Arguments {
        base_path: None,
        log: None,
        floodfill: None,
        allow_local: None,
        caps: None,
        net_id: None,
        overwrite_config: None,
        tunnel: TunnelOptions {
            exploratory_inbound_count: None,
            exploratory_inbound_len: None,
            exploratory_outbound_count: None,
            exploratory_outbound_len: None,
            insecure_tunnels: None,
        },
        reseed: ReseedOptions {
            reseed_hosts: None,
            disable_force_ipv4: None,
            disable_reseed: None,
            force_reseed: None,
            reseed_threshold: None,
        },
        metrics: MetricsOptions {
            disable_metrics: None,
            metrics_server_port: None,
        },
        http_proxy: HttpProxyOptions {
            http_outproxy: None,
            http_proxy_host: None,
            http_proxy_port: None,
        },
        socks_proxy: SocksProxyOptions {
            socks_proxy_host: None,
            socks_proxy_port: None
        },
        transit: TransitOptions {
            max_transit_tunnels: None,
            disable_transit_tunnels: None
        },
        port_forwarding: PortForwardingOptions {
            disable_nat_pmp: None,
            disable_upnp: None,
            upnp_name: None
        },
        router_ui: RouterUiOptions {
            disable_ui: Some(true),
            refresh_interval: None,
            theme: None,
            web_ui_port:None
        },
        command: None,
    };
    tokio::spawn(async move {
        if let Err(e) = emissary_cli::run(emissary_args).await {
            eprintln!("Emissary Router Error: {:?}", e);
        }
    });

    println!(" {}", "Background process started".blue());
}

fn wait_for_upstream(port: u16) -> bool {
    println!("{} Connecting to upstream (Port{})...", "[NET]".bold().white(), port);
    io::stdout().flush().unwrap();

    for _ in 0..60 {
        if TcpStream::connect(format!("127.0.0.7:{}", port)).is_ok() {
            println!(" {}", "Connected".green());
            return true;
        }
        thread::sleep(Duration::from_secs(1));
        print!(".");
        io::stdout().flush().unwrap();
    }
    println!(" {}", "Timeout".bright_red());
    false
}

async fn handle_request(
    client: Client,
    base_url: String,
    path: warp::path::FullPath,
    method: warp::http::Method,
    _headers: warp::http::HeaderMap,
    body: impl futures_util::Stream<Item = Result<impl bytes::Buf, warp::Error>> + Send + Sync + 'static,
) -> Result<impl warp::Reply, warp::Rejection> {
    let url = format!("{}{}", base_url, path.as_str());
    let reqwest_body_stream = body.map_ok(|mut buf| {
        buf.copy_to_bytes(buf.remaining())
    }).map_err(|e| {
        Box::new(e) as Box<dyn std::error::Error + Send + Sync>
    });
    let req_body = reqwest::Body::wrap_stream(reqwest_body_stream);
    let response = client.request(method, &url).body(req_body).send().await;

    match response {
        Ok(res) => {
            let status = res.status();
            let body = res.bytes_stream();
            Ok(warp::reply::with_status(warp::reply::html(warp::hyper::Body::wrap_stream(body)), status))

        }
        Err(_) => Ok(warp::reply::with_status(warp::reply::html("<h1>Error</h1><p>Upstream I2P connection failed.</p>".into()), warp::http::StatusCode::BAD_GATEWAY))
    }
}