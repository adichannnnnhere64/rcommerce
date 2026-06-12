use axum::Router;
use std::{
    net::{IpAddr, SocketAddr},
    str::FromStr,
};
use tokio::sync::oneshot::Sender;

#[derive(Clone)]
// The main Axum struct.
pub struct Axum {
    pub web_address: String,
    pub port: u16,
    pub router: Router,
}

// Configuration struct for our Axum.
pub struct Config {
    pub web_address: String,
    pub port: u16,
    pub router: Router,
}

// fn new() returns a new Axum struct.
pub fn new(config: Config) -> Axum {
    Axum {
        web_address: config.web_address,
        port: config.port,
        router: config.router,
    }
}

// Axum contains functionalities to run the server.
impl Axum {
    // aync fn run_server() starts the axum server, ready to listen to requests, and then handle based on the axum
    // configuration provided.
    pub fn run_sever(self, shutdown_signal: Sender<()>) -> Result<(), Box<dyn std::error::Error>> {
        // We want to initialise a tracer (This could be run in a seperate thread on a seperate server)

        // Attempt to parse string of loopback address to u8.
        let host = match IpAddr::from_str(&self.web_address) {
            Ok(host) => host,
            Err(err) => return Err(Box::new(err)),
        };

        // Create a new socket.
        let socket_address = SocketAddr::new(host, self.port);

        tokio::spawn(async move {
            // Bind our socket with the provided socket address.
            // We also then start serving the web server, this will then block the application from running.
            // We also add a signal receiver that listens to a sender signal. Once that signal is received,
            // We can then unblock the application to shutdown gracefully.
            let listener = match tokio::net::TcpListener::bind(socket_address).await {
                Ok(listener) => listener,
                Err(_) => {
                    shutdown_signal.send(()).ok();
                    return;
                }
            };

            // Here we just wait for the blocked application to either receive a signal, or an error that requires the server to exit.
            // This allows us to atleast propergate the error the call stack.
            if axum::serve(listener, self.router).await.is_err() {
                shutdown_signal.send(()).ok();
            };
        });

        Ok(())
    }
}
