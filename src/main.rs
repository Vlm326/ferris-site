use axum::{routing::get, response::Html, Router};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(index))
        // всё из папки ./static будет доступно по URL /static/...
        .nest_service("/static", ServeDir::new("static"));

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("Listening on http://{}", addr);

    let listener = TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn index() -> Html<String> {
    let html = r#"
<!DOCTYPE html>
<html lang="ru">
<head>
    <meta charset="UTF-8" />
    <title>РАСТПОБЕДА.РФ</title>
    <style>
        * {
            box-sizing: border-box;
        }

        body {
            margin: 0;
            font-family: system-ui, -apple-system, BlinkMacSystemFont,
                "Segoe UI", sans-serif;
            background-color: #ffffff;
        }

        .top-bar {
            height: 56px;
            background-color: #00ADD8;
            display: flex;
            align-items: center;
            padding: 0 24px;
        }

        .top-bar-logo {
            font-weight: 900;
            font-size: 24px;
            color: #ffffff;
            letter-spacing: 1px;
        }

        .container {
            display: flex;
            flex-direction: column;
            align-items: center;
            margin-top: 40px;
        }

        .title {
            font-size: 56px;
            font-weight: 900;
            color: #00ADD8;
            letter-spacing: 4px;
            margin-bottom: 32px;
        }

        .mascot {
            image-rendering: pixelated;
            width: 260px;
            height: auto;
        }
    </style>
</head>
<body>
    <div class="top-bar">
        <div class="top-bar-logo">🦀 RUST</div>
    </div>
    <div class="container">
        <div class="title">РАСТПОБЕДА.РФ</div>
        <img
            class="mascot"
            src="https://rustacean.net/more-crabby-things/dancing-ferris.gif"
            alt="Ferris"
        />
        <img
            class="mascot"
            src="/static/ferris_mk.png"
            alt="Happy Ferris"
        />
        <img
            class="mascot"
            src="/static/ferris_win.png"
            alt="Hello Ferris"
        />
    </div>
</body>
</html>
"#;

    Html(html.to_string())
}
