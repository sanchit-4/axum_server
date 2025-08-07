use axum::{routing::get, Router};
use std::net::SocketAddr;
use axum::Json;
use serde::Serialize;

#[derive(Serialize)]
struct User {
    id: u32,
    username: String,
}

// This is the main entry point for our application.
// The `#[tokio::main]` attribute is a macro that transforms our `async fn main`
// into a standard `fn main` and sets up the Tokio runtime for us.
#[tokio::main]
async fn main() {
    // Build our application router. A router is used to map incoming
    // requests to specific handler functions.
    let app = Router::new()
        // We create a GET route for the path "/" that will be handled
        // by the `root_handler` function.
        .route("/", get(root_handler))
        .route("/api/user", get(get_user_handler));

    // Define the address and port the server will listen on.
    // 127.0.0.1 is the local loopback address (localhost), and 3000 is the port.
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("listening on http://{}", addr);

    // Run the server.
    // `axum::serve` takes a listener and our router.
    // The `.await` is crucial because running a server is an async operation.
    // The server will run forever until you stop the program.
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn get_user_handler() -> Json<User> {
    // Create an instance of our User struct
    let user = User {
        id: 1337,
        username: String::from("alice"),
    };

    // Wrap it in `Json()` to tell Axum to serialize it
    // and set the correct `Content-Type: application/json` header.
    Json(user)
}

// This is our handler function.
// It's an `async` function that takes no input and returns a static string slice.
// Axum knows how to convert `&'static str` into a valid HTTP response.
async fn root_handler() -> &'static str {
    "Hello, World!"
}